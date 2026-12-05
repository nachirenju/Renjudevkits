use crate::{RecordStore, Result, corrupt, load_record, validate_limit};
use renju_core::Symmetry;
use renju_record::{
    GameRecord, NodeId, Position, PositionMatch, RecordId, ReplayPolicy, SourceRef, position_key,
};
use rusqlite::params;

/// Complete position matching. Both modes include the side to move and the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchMode {
    Exact,
    Symmetric,
}

impl MatchMode {
    fn key_column(self) -> &'static str {
        match self {
            Self::Exact => "exact_key",
            Self::Symmetric => "canonical_key",
        }
    }

    fn key(self, position: &Position) -> String {
        position_key(position, self == Self::Symmetric)
    }
}

impl RecordStore {
    /// Find matching nodes in (record ID, decimal node ID) binary order.
    /// Use the final hit's source as the next page cursor for this query.
    pub fn search(
        &self,
        position: &Position,
        mode: MatchMode,
        after: Option<&SourceRef>,
        limit: u32,
    ) -> Result<Vec<PositionMatch>> {
        validate_limit(limit)?;
        let key = mode.key(position);
        let tx = self.connection.unchecked_transaction()?;
        let matches = {
            let mut stmt = tx.prepare(&position_query(mode, after.is_some()))?;
            let mut rows = stmt.query(params![
                key,
                after.map(|source| &source.record_id.0),
                after.map(|source| String::from(source.node_id)),
                limit,
            ])?;
            let mut matches = Vec::new();
            let mut current_record: Option<GameRecord> = None;
            while let Some(row) = rows.next()? {
                let id = RecordId(row.get(0)?);
                let node_text: String = row.get(1)?;
                let exact_key: String = row.get(2)?;
                let node_id = NodeId::try_from(node_text.clone()).map_err(|e| corrupt(&id, e))?;
                if String::from(node_id) != node_text {
                    return Err(corrupt(&id, "indexed node ID is not canonical decimal"));
                }
                if current_record.as_ref().is_none_or(|record| record.id != id) {
                    current_record = load_record(&tx, &id)?;
                }
                let record = current_record
                    .as_ref()
                    .ok_or_else(|| corrupt(&id, "indexed record is missing"))?;
                let node = record
                    .tree()
                    .node(node_id)
                    .map_err(|e| corrupt(&id, e.to_string()))?;
                let recorded = record
                    .replay(node_id, ReplayPolicy::Structural)
                    .map_err(|e| corrupt(&id, e.to_string()))?
                    .position;
                if position_key(&recorded, false) != exact_key
                    || recorded.rules() != position.rules()
                    || recorded.side_to_move() != position.side_to_move()
                    || recorded.context() != position.context()
                {
                    return Err(corrupt(
                        &id,
                        "indexed position does not match the record or query",
                    ));
                }
                let symmetries = match mode {
                    MatchMode::Exact => &Symmetry::ALL[..1],
                    MatchMode::Symmetric => &Symmetry::ALL[..],
                };
                let to_query = symmetries
                    .iter()
                    .position(|symmetry| symmetry.board(recorded.board()) == *position.board())
                    .ok_or_else(|| corrupt(&id, "indexed board does not match the query"))?;
                matches.push(PositionMatch {
                    source: SourceRef {
                        record_id: id,
                        node_id,
                        extensions: Default::default(),
                    },
                    position: recorded,
                    annotations: node.annotations().clone(),
                    to_query: to_query as u8,
                });
            }
            matches
        };
        tx.commit()?;
        Ok(matches)
    }

    /// Find distinct matching record IDs in binary order, starting after `after`.
    /// This only reads the position index. `search` also validates each hit against its record.
    pub fn search_records(
        &self,
        position: &Position,
        mode: MatchMode,
        after: Option<&RecordId>,
        limit: u32,
    ) -> Result<Vec<RecordId>> {
        validate_limit(limit)?;
        let key = mode.key(position);
        let mut stmt = self
            .connection
            .prepare(&record_query(mode, after.is_some()))?;
        let rows = stmt.query_map(params![key, after.map(|id| &id.0), limit], |row| {
            Ok(RecordId(row.get(0)?))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

fn position_query(mode: MatchMode, paged: bool) -> String {
    let key = mode.key_column();
    let cursor = if paged {
        "AND (record_id, node_id) > (?2, ?3)"
    } else {
        ""
    };
    format!(
        "SELECT record_id, node_id, exact_key FROM positions WHERE {key} = ?1 {cursor}
             ORDER BY record_id, node_id LIMIT ?4"
    )
}

fn record_query(mode: MatchMode, paged: bool) -> String {
    let key = mode.key_column();
    let cursor = if paged { "AND record_id > ?2" } else { "" };
    format!(
        "SELECT DISTINCT record_id FROM positions WHERE {key} = ?1 {cursor}
             ORDER BY record_id LIMIT ?3"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_symmetric_queries_use_the_position_indexes() {
        let store = RecordStore::open_in_memory().unwrap();
        for (mode, index) in [
            (MatchMode::Exact, "positions_exact"),
            (MatchMode::Symmetric, "positions_canonical"),
        ] {
            for paged in [false, true] {
                for sql in [position_query(mode, paged), record_query(mode, paged)] {
                    let mut stmt = store
                        .connection
                        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                        .unwrap();
                    let values = vec!["1"; stmt.parameter_count()];
                    let details = stmt
                        .query_map(rusqlite::params_from_iter(values), |row| {
                            row.get::<_, String>(3)
                        })
                        .unwrap();
                    let plan = details
                        .collect::<rusqlite::Result<Vec<_>>>()
                        .unwrap()
                        .join("\n");
                    assert!(plan.contains("SEARCH") && plan.contains(index), "{plan}");
                    assert!(!plan.contains("TEMP B-TREE"), "{plan}");
                }
            }
        }
    }
}
