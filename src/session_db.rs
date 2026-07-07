use rusqlite::{Connection, params, Result};
use chrono::Utc;
use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};

/// A complete conversation session record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: Option<i64>,
    pub session_id: String,        // "source:user_id:timestamp"
    pub user_id: String,
    pub source: String,             // telegram, discord, cli, etc.
    pub user_input: String,         // Original user request
    pub chain_of_thought: String,   // AI's reasoning (context queries, tool calls)
    pub ai_output: String,          // Final response to user
    pub summary: String,            // Searchable summary of session
    pub status: String,             // complete, waiting_for_user, error
    pub created_at: String,         // ISO 8601 timestamp
    pub message_count: i32,         // Number of messages in conversation
    pub tokens_used: Option<i32>,   // Approximate token count
}

/// Manages the SQLite session database
pub struct SessionDatabase {
    conn: Arc<Mutex<Connection>>,
}

impl SessionDatabase {
    /// Create or open the session database
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let conn = Arc::new(Mutex::new(conn));

        // Create tables if they don't exist
        conn.lock().unwrap().execute(
            "CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL UNIQUE,
                user_id TEXT NOT NULL,
                source TEXT NOT NULL,
                user_input TEXT NOT NULL,
                chain_of_thought TEXT NOT NULL,
                ai_output TEXT NOT NULL,
                summary TEXT NOT NULL,
                status TEXT NOT NULL,
                created_at TEXT NOT NULL,
                message_count INTEGER NOT NULL,
                tokens_used INTEGER,
                UNIQUE(session_id)
            )",
            [],
        )?;

        // Create index for fast searching
        conn.lock().unwrap().execute(
            "CREATE INDEX IF NOT EXISTS idx_user_id ON sessions(user_id)",
            [],
        )?;

        conn.lock().unwrap().execute(
            "CREATE INDEX IF NOT EXISTS idx_source ON sessions(source)",
            [],
        )?;

        conn.lock().unwrap().execute(
            "CREATE INDEX IF NOT EXISTS idx_created_at ON sessions(created_at DESC)",
            [],
        )?;

        // Full-text search on summaries (manual content management)
        conn.lock().unwrap().execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS sessions_fts USING fts5(
                session_id UNINDEXED,
                summary
            )",
            [],
        )?;

        println!("📊 Session database initialized at {}", db_path);

        Ok(Self { conn })
    }

    /// Save a new session record
    pub fn save_session(&self, record: &SessionRecord) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sessions (
                session_id, user_id, source, user_input,
                chain_of_thought, ai_output, summary, status,
                created_at, message_count, tokens_used
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(session_id) DO UPDATE SET
                chain_of_thought = ?5,
                ai_output = ?6,
                summary = ?7,
                status = ?8,
                message_count = ?10,
                tokens_used = ?11",
            params![
                record.session_id,
                record.user_id,
                record.source,
                record.user_input,
                record.chain_of_thought,
                record.ai_output,
                record.summary,
                record.status,
                record.created_at,
                record.message_count,
                record.tokens_used,
            ],
        )?;

        let id = conn.last_insert_rowid();

        // Update FTS index (FTS5 doesn't support UPSERT, so delete then insert)
        conn.execute(
            "DELETE FROM sessions_fts WHERE session_id = ?1",
            params![record.session_id],
        )?;
        conn.execute(
            "INSERT INTO sessions_fts(session_id, summary) VALUES (?1, ?2)",
            params![record.session_id, record.summary],
        )?;

        println!("💾 Session saved: {} (ID: {})", record.session_id, id);

        Ok(id)
    }

    /// Search sessions by summary (full-text search)
    pub fn search_by_summary(&self, query: &str, limit: usize) -> Result<Vec<SessionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT s.* FROM sessions s
             JOIN sessions_fts fts ON s.session_id = fts.session_id
             WHERE sessions_fts MATCH ?1
             ORDER BY s.created_at DESC
             LIMIT ?2"
        )?;

        let records = stmt.query_map(params![query, limit], |row| {
            Ok(SessionRecord {
                id: Some(row.get(0)?),
                session_id: row.get(1)?,
                user_id: row.get(2)?,
                source: row.get(3)?,
                user_input: row.get(4)?,
                chain_of_thought: row.get(5)?,
                ai_output: row.get(6)?,
                summary: row.get(7)?,
                status: row.get(8)?,
                created_at: row.get(9)?,
                message_count: row.get(10)?,
                tokens_used: row.get(11)?,
            })
        })?;

        let mut results = Vec::new();
        for record in records {
            results.push(record?);
        }

        println!("🔍 Found {} sessions matching: {}", results.len(), query);

        Ok(results)
    }

    /// Get recent sessions for a user
    pub fn get_user_sessions(&self, user_id: &str, limit: usize) -> Result<Vec<SessionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT * FROM sessions
             WHERE user_id = ?1
             ORDER BY created_at DESC
             LIMIT ?2"
        )?;

        let records = stmt.query_map(params![user_id, limit], |row| {
            Ok(SessionRecord {
                id: Some(row.get(0)?),
                session_id: row.get(1)?,
                user_id: row.get(2)?,
                source: row.get(3)?,
                user_input: row.get(4)?,
                chain_of_thought: row.get(5)?,
                ai_output: row.get(6)?,
                summary: row.get(7)?,
                status: row.get(8)?,
                created_at: row.get(9)?,
                message_count: row.get(10)?,
                tokens_used: row.get(11)?,
            })
        })?;

        let mut results = Vec::new();
        for record in records {
            results.push(record?);
        }

        Ok(results)
    }

    /// Get sessions by source (telegram, discord, etc.)
    pub fn get_source_sessions(&self, source: &str, limit: usize) -> Result<Vec<SessionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT * FROM sessions
             WHERE source = ?1
             ORDER BY created_at DESC
             LIMIT ?2"
        )?;

        let records = stmt.query_map(params![source, limit], |row| {
            Ok(SessionRecord {
                id: Some(row.get(0)?),
                session_id: row.get(1)?,
                user_id: row.get(2)?,
                source: row.get(3)?,
                user_input: row.get(4)?,
                chain_of_thought: row.get(5)?,
                ai_output: row.get(6)?,
                summary: row.get(7)?,
                status: row.get(8)?,
                created_at: row.get(9)?,
                message_count: row.get(10)?,
                tokens_used: row.get(11)?,
            })
        })?;

        let mut results = Vec::new();
        for record in records {
            results.push(record?);
        }

        Ok(results)
    }

    /// Get a specific session by ID
    pub fn get_session(&self, session_id: &str) -> Result<Option<SessionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT * FROM sessions WHERE session_id = ?1"
        )?;

        let mut rows = stmt.query(params![session_id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(SessionRecord {
                id: Some(row.get(0)?),
                session_id: row.get(1)?,
                user_id: row.get(2)?,
                source: row.get(3)?,
                user_input: row.get(4)?,
                chain_of_thought: row.get(5)?,
                ai_output: row.get(6)?,
                summary: row.get(7)?,
                status: row.get(8)?,
                created_at: row.get(9)?,
                message_count: row.get(10)?,
                tokens_used: row.get(11)?,
            }))
        } else {
            Ok(None)
        }
    }

    /// Get database statistics
    pub fn get_stats(&self) -> Result<(i64, i64, i64)> {
        let conn = self.conn.lock().unwrap();
        let total: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sessions",
            [],
            |row| row.get(0)
        )?;

        let completed: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sessions WHERE status = 'complete'",
            [],
            |row| row.get(0)
        )?;

        let total_messages: i64 = conn.query_row(
            "SELECT SUM(message_count) FROM sessions",
            [],
            |row| row.get(0)
        ).unwrap_or(0);

        Ok((total, completed, total_messages))
    }

    /// Delete old sessions (older than N days)
    pub fn cleanup_old_sessions(&self, days: i64) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let cutoff = Utc::now() - chrono::Duration::days(days);
        let cutoff_str = cutoff.to_rfc3339();

        let deleted = conn.execute(
            "DELETE FROM sessions WHERE created_at < ?1",
            params![cutoff_str],
        )?;

        // Clean FTS index
        conn.execute(
            "DELETE FROM sessions_fts WHERE session_id NOT IN (SELECT session_id FROM sessions)",
            [],
        )?;

        if deleted > 0 {
            println!("🗑️  Cleaned up {} old sessions (older than {} days)", deleted, days);
        }

        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_database() {
        let db = SessionDatabase::new(":memory:").unwrap();

        let record = SessionRecord {
            id: None,
            session_id: "test:123:2026-01-01".to_string(),
            user_id: "123".to_string(),
            source: "cli".to_string(),
            user_input: "What's my email?".to_string(),
            chain_of_thought: "Searched vector DB for email".to_string(),
            ai_output: "Your email is test@example.com".to_string(),
            summary: "User asked for their email address".to_string(),
            status: "complete".to_string(),
            created_at: Utc::now().to_rfc3339(),
            message_count: 3,
            tokens_used: Some(150),
        };

        let id = db.save_session(&record).unwrap();
        assert!(id > 0);

        let retrieved = db.get_session(&record.session_id).unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().user_input, "What's my email?");

        let results = db.search_by_summary("email", 10).unwrap();
        assert_eq!(results.len(), 1);
    }
}
