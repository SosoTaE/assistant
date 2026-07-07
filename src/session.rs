use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use chrono::{DateTime, Utc, Duration};
use crate::models::Message;

/// Represents a single conversation session
#[derive(Clone)]
pub struct Session {
    pub messages: Vec<Message>,
    pub last_activity: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub completed_tasks: Vec<String>, // Track successfully completed commands to prevent re-execution
}

impl Session {
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            messages: Vec::new(),
            last_activity: now,
            created_at: now,
            completed_tasks: Vec::new(),
        }
    }

    /// Mark a task as completed (to prevent re-execution)
    pub fn mark_task_completed(&mut self, command: String) {
        if !self.completed_tasks.contains(&command) {
            self.completed_tasks.push(command);
        }
    }

    /// Check if a task was already completed
    pub fn is_task_completed(&self, command: &str) -> bool {
        self.completed_tasks.contains(&command.to_string())
    }

    /// Update last activity timestamp
    pub fn touch(&mut self) {
        self.last_activity = Utc::now();
    }

    /// Check if session has expired based on TTL
    pub fn is_expired(&self, ttl_minutes: u64) -> bool {
        let now = Utc::now();
        let ttl = Duration::minutes(ttl_minutes as i64);
        now.signed_duration_since(self.last_activity) > ttl
    }

    /// Add a message to the session
    pub fn add_message(&mut self, message: Message) {
        self.messages.push(message);
        self.touch();
    }

    /// Get messages, trimming to max if needed
    pub fn get_messages(&self, max_messages: usize) -> Vec<Message> {
        if self.messages.len() <= max_messages {
            self.messages.clone()
        } else {
            // Keep the first message (system prompt) and the most recent messages
            let mut result = Vec::new();
            if !self.messages.is_empty() {
                result.push(self.messages[0].clone()); // System prompt

                let start_idx = self.messages.len().saturating_sub(max_messages - 1);
                result.extend_from_slice(&self.messages[start_idx..]);
            }
            result
        }
    }
}

/// Manages all active sessions
pub struct SessionManager {
    sessions: Arc<Mutex<HashMap<String, Session>>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Generate session ID from source and user_id
    pub fn generate_session_id(source: &str, user_id: &str) -> String {
        format!("{}:{}", source, user_id)
    }

    /// Get or create a session
    pub fn get_or_create(&self, session_id: String) -> Session {
        let mut sessions = self.sessions.lock().unwrap();

        sessions.entry(session_id.clone())
            .or_insert_with(Session::new)
            .clone()
    }

    /// Update a session
    pub fn update(&self, session_id: String, session: Session) {
        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(session_id, session);
    }

    /// Prune expired sessions
    pub fn prune_expired(&self, ttl_minutes: u64) -> usize {
        let mut sessions = self.sessions.lock().unwrap();
        let initial_count = sessions.len();

        sessions.retain(|_, session| !session.is_expired(ttl_minutes));

        let removed = initial_count - sessions.len();
        if removed > 0 {
            println!("🧹 Pruned {} expired session(s)", removed);
        }
        removed
    }

    /// Get session count (for monitoring)
    pub fn count(&self) -> usize {
        self.sessions.lock().unwrap().len()
    }

    /// Clear a specific session
    pub fn clear(&self, session_id: &str) -> bool {
        let mut sessions = self.sessions.lock().unwrap();
        sessions.remove(session_id).is_some()
    }

    /// Get all session IDs (for debugging)
    pub fn list_sessions(&self) -> Vec<String> {
        let sessions = self.sessions.lock().unwrap();
        sessions.keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_expiry() {
        let mut session = Session::new();
        assert!(!session.is_expired(30));

        // Simulate old activity
        session.last_activity = Utc::now() - Duration::minutes(31);
        assert!(session.is_expired(30));
    }

    #[test]
    fn test_session_manager() {
        let manager = SessionManager::new();
        let session_id = SessionManager::generate_session_id("cli", "user123");

        let session = manager.get_or_create(session_id.clone());
        assert_eq!(session.messages.len(), 0);

        assert_eq!(manager.count(), 1);
    }

    #[test]
    fn test_message_trimming() {
        let mut session = Session::new();

        // Add system message
        session.add_message(Message {
            role: "system".to_string(),
            content: "System prompt".to_string(),
        });

        // Add many messages
        for i in 0..100 {
            session.add_message(Message {
                role: "user".to_string(),
                content: format!("Message {}", i),
            });
        }

        let trimmed = session.get_messages(10);
        assert_eq!(trimmed.len(), 10);
        assert_eq!(trimmed[0].content, "System prompt"); // System message preserved
    }
}
