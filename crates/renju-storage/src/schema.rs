use crate::{Result, StorageError, decode_record, index_record};
use renju_record::RecordId;
use rusqlite::{Connection, TransactionBehavior};

const APPLICATION_ID: i64 = 0x524a5354; // RJST
const VERSION: i64 = 2;

const CREATE_RECORDS: &str = "
    CREATE TABLE records (
        id TEXT PRIMARY KEY,
        document BLOB NOT NULL
    ) STRICT, WITHOUT ROWID;";

const CREATE_POSITIONS: &str = "
    CREATE TABLE positions (
        record_id TEXT NOT NULL REFERENCES records(id) ON DELETE CASCADE,
        node_id TEXT NOT NULL,
        exact_key TEXT NOT NULL,
        canonical_key TEXT NOT NULL,
        PRIMARY KEY (record_id, node_id)
    ) STRICT, WITHOUT ROWID;
    CREATE INDEX positions_exact ON positions(exact_key, record_id, node_id);
    CREATE INDEX positions_canonical ON positions(canonical_key, record_id, node_id);";

pub(crate) const INSERT_POSITION: &str =
    "INSERT INTO positions (record_id, node_id, exact_key, canonical_key) VALUES (?1, ?2, ?3, ?4)";

pub(crate) fn migrate(connection: &mut Connection) -> Result<()> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let app_id: i64 = tx.pragma_query_value(None, "application_id", |row| row.get(0))?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match (app_id, version) {
        (0, 0) => {
            let has_objects: bool =
                tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |row| {
                    row.get(0)
                })?;
            if has_objects {
                return Err(StorageError::ForeignDatabase);
            }
            tx.execute_batch(CREATE_RECORDS)?;
            tx.pragma_update(None, "application_id", APPLICATION_ID)?;
        }
        (APPLICATION_ID, 1 | VERSION) => {}
        (APPLICATION_ID, _) => return Err(StorageError::UnsupportedSchema(version)),
        _ => return Err(StorageError::ForeignDatabase),
    }
    if version < VERSION {
        tx.execute_batch(CREATE_POSITIONS)?;
        {
            let mut select = tx.prepare("SELECT id, document FROM records")?;
            let mut rows = select.query([])?;
            let mut insert = tx.prepare(INSERT_POSITION)?;
            while let Some(row) = rows.next()? {
                let id = RecordId(row.get(0)?);
                let document: Vec<u8> = row.get(1)?;
                index_record(&mut insert, &decode_record(&id, &document)?)?;
            }
        }
        tx.pragma_update(None, "user_version", VERSION)?;
    }
    tx.commit()?;
    Ok(())
}
