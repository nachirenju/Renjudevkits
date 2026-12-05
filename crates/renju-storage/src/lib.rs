//! SQLite persistence for Renju SDK records.
#![doc = include_str!("../README.md")]

mod schema;
mod search;

pub use search::MatchMode;

use renju_record::{
    GameRecord, Metadata, RecordError, RecordId, position_key, read_json, write_json,
};
use rusqlite::{Connection, OptionalExtension, Statement, TransactionBehavior, params};
use std::{fmt, path::Path, time::Duration};

/// Database, input, or validation failure.
#[derive(Debug)]
pub enum StorageError {
    Sqlite(rusqlite::Error),
    InvalidRecord(RecordError),
    DuplicateRecord(RecordId),
    RecordNotFound(RecordId),
    CorruptRecord { id: RecordId, reason: String },
    ForeignDatabase,
    UnsupportedSchema(i64),
    InvalidLimit(u32),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(e) => write!(f, "SQLite: {e}"),
            Self::InvalidRecord(e) => write!(f, "invalid record: {e}"),
            Self::DuplicateRecord(id) => write!(f, "record {:?} already exists", id.0),
            Self::RecordNotFound(id) => write!(f, "record {:?} not found", id.0),
            Self::CorruptRecord { id, reason } => write!(f, "record {:?}: {reason}", id.0),
            Self::ForeignDatabase => f.write_str("database does not belong to renju-storage"),
            Self::UnsupportedSchema(version) => write!(f, "unsupported storage schema {version}"),
            Self::InvalidLimit(limit) => {
                write!(f, "page limit {limit} is outside 1..={MAX_PAGE_SIZE}")
            }
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(err) => Some(err),
            Self::InvalidRecord(err) => Some(err),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<RecordError> for StorageError {
    fn from(value: RecordError) -> Self {
        Self::InvalidRecord(value)
    }
}

pub type Result<T> = std::result::Result<T, StorageError>;
pub const MAX_PAGE_SIZE: u32 = 1_000;

#[derive(Clone, Debug, PartialEq)]
pub struct RecordSummary {
    pub id: RecordId,
    pub metadata: Metadata,
}

/// One connection to a native SQLite record collection.
pub struct RecordStore {
    connection: Connection,
}

impl RecordStore {
    /// Open or create a database and apply outstanding schema migrations atomically.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_connection(Connection::open(path)?)
    }

    /// Open a new in-memory database.
    pub fn open_in_memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory()?)
    }

    fn from_connection(mut connection: Connection) -> Result<Self> {
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        connection.pragma_update(None, "trusted_schema", false)?;
        schema::migrate(&mut connection)?;
        Ok(Self { connection })
    }

    /// Save a new record. An existing record ID is an error.
    pub fn insert(&mut self, record: &GameRecord) -> Result<()> {
        self.import_batch([record])
    }

    /// Save records and all their positions in a single transaction.
    pub fn import_batch<'a>(
        &mut self,
        records: impl IntoIterator<Item = &'a GameRecord>,
    ) -> Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        {
            let mut insert_record = tx.prepare(
                "INSERT INTO records (id, document) VALUES (?1, ?2) ON CONFLICT(id) DO NOTHING",
            )?;
            let mut insert_position = tx.prepare(schema::INSERT_POSITION)?;
            for record in records {
                let document = encode_record(record)?;
                if insert_record.execute(params![record.id.0, document])? == 0 {
                    return Err(StorageError::DuplicateRecord(record.id.clone()));
                }
                index_record(&mut insert_position, record)?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Replace an existing record and rebuild all its indexed positions atomically.
    pub fn replace(&mut self, record: &GameRecord) -> Result<()> {
        let document = encode_record(record)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        store_document(&tx, &record.id, &document)?;
        tx.execute("DELETE FROM positions WHERE record_id = ?1", [&record.id.0])?;
        index_record(&mut tx.prepare(schema::INSERT_POSITION)?, record)?;
        tx.commit()?;
        Ok(())
    }

    pub fn load(&self, id: &RecordId) -> Result<Option<GameRecord>> {
        load_record(&self.connection, id)
    }

    /// List up to `limit` summaries in binary record ID order, starting after `after`.
    pub fn list(&self, after: Option<&RecordId>, limit: u32) -> Result<Vec<RecordSummary>> {
        validate_limit(limit)?;
        let cursor = if after.is_some() { "WHERE id > ?1" } else { "" };
        let mut stmt = self.connection.prepare(&format!(
            "SELECT id, CASE WHEN json_valid(CAST(document AS TEXT))
                 THEN json_extract(CAST(document AS TEXT), '$.record.metadata') END
             FROM records {cursor} ORDER BY id LIMIT ?2"
        ))?;
        let mut rows = stmt.query(params![after.map(|id| &id.0), limit])?;
        let mut summaries = Vec::new();
        while let Some(row) = rows.next()? {
            let id = RecordId(row.get(0)?);
            let value: Option<String> = row.get(1)?;
            let metadata = value.ok_or_else(|| corrupt(&id, "missing or invalid metadata"))?;
            summaries.push(RecordSummary {
                metadata: serde_json::from_str(&metadata)
                    .map_err(|e| corrupt(&id, e.to_string()))?,
                id,
            });
        }
        Ok(summaries)
    }

    /// Replace the metadata of an existing record. Its indexed positions stay valid.
    pub fn update_metadata(&mut self, id: &RecordId, metadata: Metadata) -> Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut record =
            load_record(&tx, id)?.ok_or_else(|| StorageError::RecordNotFound(id.clone()))?;
        record.metadata = metadata;
        store_document(&tx, id, &encode_record(&record)?)?;
        tx.commit()?;
        Ok(())
    }

    /// Delete the record and its positions. Returns whether the record was present.
    pub fn delete(&mut self, id: &RecordId) -> Result<bool> {
        Ok(self
            .connection
            .execute("DELETE FROM records WHERE id = ?1", [&id.0])?
            != 0)
    }
}

fn validate_limit(limit: u32) -> Result<()> {
    if (1..=MAX_PAGE_SIZE).contains(&limit) {
        Ok(())
    } else {
        Err(StorageError::InvalidLimit(limit))
    }
}

fn corrupt(id: &RecordId, reason: impl Into<String>) -> StorageError {
    StorageError::CorruptRecord {
        id: id.clone(),
        reason: reason.into(),
    }
}

fn encode_record(record: &GameRecord) -> Result<Vec<u8>> {
    let bytes = write_json(record)?;
    // Flattened extensions are public and may collide with reserved JSON fields.
    if read_json(&bytes)? != *record {
        return Err(RecordError("record changes during JSON serialization".into()).into());
    }
    Ok(bytes)
}

fn decode_record(id: &RecordId, document: &[u8]) -> Result<GameRecord> {
    let record = read_json(document).map_err(|e| corrupt(id, e.to_string()))?;
    if record.id != *id {
        return Err(corrupt(id, "stored ID does not match the document"));
    }
    Ok(record)
}

fn load_record(connection: &Connection, id: &RecordId) -> Result<Option<GameRecord>> {
    let document = connection
        .query_row(
            "SELECT document FROM records WHERE id = ?1",
            [&id.0],
            |row| row.get::<_, Vec<u8>>(0),
        )
        .optional()?;
    document.map(|bytes| decode_record(id, &bytes)).transpose()
}

fn store_document(connection: &Connection, id: &RecordId, document: &[u8]) -> Result<()> {
    if connection.execute(
        "UPDATE records SET document = ?2 WHERE id = ?1",
        params![id.0, document],
    )? == 0
    {
        return Err(StorageError::RecordNotFound(id.clone()));
    }
    Ok(())
}

fn index_record(insert: &mut Statement<'_>, record: &GameRecord) -> Result<()> {
    record.visit_positions(|node_id, position| {
        insert.execute(params![
            record.id.0,
            String::from(node_id),
            position_key(position, false),
            position_key(position, true),
        ])?;
        Ok(())
    })
}
