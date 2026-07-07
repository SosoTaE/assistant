use serde::{Serialize, Deserialize};
use rusqlite::{Connection, params, Result};
use std::sync::{Arc, Mutex};
use chrono::Utc;
use crate::models::{ChatRequest, Message};
use crate::providers::ai_trait::AiProvider;

/// Represents the status of a task or subtask
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    Pending,      // Not started yet
    InProgress,   // Currently executing
    Blocked,      // Waiting for dependencies
    Completed,    // Successfully finished
    Failed,       // Execution failed
    Skipped,      // Skipped due to conditional logic
}

impl TaskStatus {
    pub fn to_string(&self) -> String {
        match self {
            TaskStatus::Pending => "pending".to_string(),
            TaskStatus::InProgress => "in_progress".to_string(),
            TaskStatus::Blocked => "blocked".to_string(),
            TaskStatus::Completed => "completed".to_string(),
            TaskStatus::Failed => "failed".to_string(),
            TaskStatus::Skipped => "skipped".to_string(),
        }
    }

    pub fn from_string(s: &str) -> Self {
        match s {
            "pending" => TaskStatus::Pending,
            "in_progress" => TaskStatus::InProgress,
            "blocked" => TaskStatus::Blocked,
            "completed" => TaskStatus::Completed,
            "failed" => TaskStatus::Failed,
            "skipped" => TaskStatus::Skipped,
            _ => TaskStatus::Pending,
        }
    }
}

/// Represents a single subtask within a plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubTask {
    pub id: usize,
    pub description: String,
    pub tool_name: Option<String>,
    pub tool_args: Option<String>,  // JSON string
    pub depends_on: Vec<usize>,     // IDs of subtasks that must complete first
    pub expected_outcome: String,
    pub actual_outcome: Option<String>,
    pub status: TaskStatus,
    pub error_message: Option<String>,
    pub retry_count: u32,
    pub max_retries: u32,
}

impl SubTask {
    pub fn new(id: usize, description: String) -> Self {
        Self {
            id,
            description,
            tool_name: None,
            tool_args: None,
            depends_on: Vec::new(),
            expected_outcome: String::new(),
            actual_outcome: None,
            status: TaskStatus::Pending,
            error_message: None,
            retry_count: 0,
            max_retries: 3,
        }
    }

    pub fn can_execute(&self, completed_tasks: &[usize]) -> bool {
        if self.status != TaskStatus::Pending && self.status != TaskStatus::Failed {
            return false;
        }

        // Check if all dependencies are completed
        self.depends_on.iter().all(|dep_id| completed_tasks.contains(dep_id))
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self.status, TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Skipped)
    }
}

/// Represents a complete task plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskPlan {
    pub plan_id: String,
    pub user_id: String,
    pub source: String,
    pub goal: String,
    pub subtasks: Vec<SubTask>,
    pub current_step: usize,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
}

impl TaskPlan {
    pub fn new(plan_id: String, user_id: String, source: String, goal: String) -> Self {
        Self {
            plan_id,
            user_id,
            source,
            goal,
            subtasks: Vec::new(),
            current_step: 0,
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
            completed_at: None,
        }
    }

    pub fn add_subtask(&mut self, subtask: SubTask) {
        self.subtasks.push(subtask);
        self.updated_at = Utc::now().to_rfc3339();
    }

    pub fn get_next_executable_task(&self) -> Option<&SubTask> {
        let completed_ids: Vec<usize> = self.subtasks
            .iter()
            .filter(|st| st.status == TaskStatus::Completed)
            .map(|st| st.id)
            .collect();

        self.subtasks
            .iter()
            .find(|st| st.can_execute(&completed_ids))
    }

    pub fn update_subtask_status(&mut self, subtask_id: usize, status: TaskStatus, outcome: Option<String>, error: Option<String>) {
        if let Some(subtask) = self.subtasks.iter_mut().find(|st| st.id == subtask_id) {
            subtask.status = status;
            subtask.actual_outcome = outcome;
            subtask.error_message = error;
            self.updated_at = Utc::now().to_rfc3339();
        }
    }

    pub fn is_complete(&self) -> bool {
        self.subtasks.iter().all(|st| st.is_terminal())
    }

    pub fn is_successful(&self) -> bool {
        self.is_complete() && self.subtasks.iter().all(|st| {
            st.status == TaskStatus::Completed || st.status == TaskStatus::Skipped
        })
    }

    pub fn progress_percentage(&self) -> f32 {
        if self.subtasks.is_empty() {
            return 0.0;
        }

        let completed = self.subtasks.iter().filter(|st| st.is_terminal()).count();
        (completed as f32 / self.subtasks.len() as f32) * 100.0
    }

    pub fn get_summary(&self) -> String {
        let total = self.subtasks.len();
        let completed = self.subtasks.iter().filter(|st| st.status == TaskStatus::Completed).count();
        let failed = self.subtasks.iter().filter(|st| st.status == TaskStatus::Failed).count();
        let in_progress = self.subtasks.iter().filter(|st| st.status == TaskStatus::InProgress).count();

        format!(
            "Plan: {}\nProgress: {:.1}% ({}/{} completed, {} failed, {} in progress)",
            self.goal,
            self.progress_percentage(),
            completed,
            total,
            failed,
            in_progress
        )
    }
}

/// Manages task plans in SQLite database
pub struct PlannerDatabase {
    conn: Arc<Mutex<Connection>>,
}

impl PlannerDatabase {
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let conn = Arc::new(Mutex::new(conn));

        // Create plans table
        conn.lock().unwrap().execute(
            "CREATE TABLE IF NOT EXISTS task_plans (
                plan_id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                source TEXT NOT NULL,
                goal TEXT NOT NULL,
                current_step INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                completed_at TEXT
            )",
            [],
        )?;

        // Create indexes
        conn.lock().unwrap().execute(
            "CREATE INDEX IF NOT EXISTS idx_user_id ON task_plans(user_id)",
            [],
        )?;

        conn.lock().unwrap().execute(
            "CREATE INDEX IF NOT EXISTS idx_created_at ON task_plans(created_at DESC)",
            [],
        )?;

        // Create subtasks table
        conn.lock().unwrap().execute(
            "CREATE TABLE IF NOT EXISTS subtasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                plan_id TEXT NOT NULL,
                subtask_id INTEGER NOT NULL,
                description TEXT NOT NULL,
                tool_name TEXT,
                tool_args TEXT,
                depends_on TEXT NOT NULL,
                expected_outcome TEXT NOT NULL,
                actual_outcome TEXT,
                status TEXT NOT NULL,
                error_message TEXT,
                retry_count INTEGER NOT NULL,
                max_retries INTEGER NOT NULL,
                FOREIGN KEY (plan_id) REFERENCES task_plans(plan_id)
            )",
            [],
        )?;

        conn.lock().unwrap().execute(
            "CREATE INDEX IF NOT EXISTS idx_plan_id ON subtasks(plan_id)",
            [],
        )?;

        println!("📋 Planner database initialized at {}", db_path);

        Ok(Self { conn })
    }

    /// Save a task plan to the database
    pub fn save_plan(&self, plan: &TaskPlan) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // Insert or update plan
        conn.execute(
            "INSERT INTO task_plans (plan_id, user_id, source, goal, current_step, created_at, updated_at, completed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(plan_id) DO UPDATE SET
                current_step = ?5,
                updated_at = ?7,
                completed_at = ?8",
            params![
                plan.plan_id,
                plan.user_id,
                plan.source,
                plan.goal,
                plan.current_step,
                plan.created_at,
                plan.updated_at,
                plan.completed_at,
            ],
        )?;

        // Delete existing subtasks for this plan
        conn.execute(
            "DELETE FROM subtasks WHERE plan_id = ?1",
            params![plan.plan_id],
        )?;

        // Insert all subtasks
        for subtask in &plan.subtasks {
            let depends_on_json = serde_json::to_string(&subtask.depends_on).unwrap();

            conn.execute(
                "INSERT INTO subtasks (plan_id, subtask_id, description, tool_name, tool_args,
                                      depends_on, expected_outcome, actual_outcome, status,
                                      error_message, retry_count, max_retries)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    plan.plan_id,
                    subtask.id,
                    subtask.description,
                    subtask.tool_name,
                    subtask.tool_args,
                    depends_on_json,
                    subtask.expected_outcome,
                    subtask.actual_outcome,
                    subtask.status.to_string(),
                    subtask.error_message,
                    subtask.retry_count,
                    subtask.max_retries,
                ],
            )?;
        }

        println!("💾 Plan saved: {} ({} subtasks)", plan.plan_id, plan.subtasks.len());

        Ok(())
    }

    /// Load a task plan from the database
    pub fn load_plan(&self, plan_id: &str) -> Result<Option<TaskPlan>> {
        let conn = self.conn.lock().unwrap();

        // Load plan metadata
        let mut stmt = conn.prepare(
            "SELECT plan_id, user_id, source, goal, current_step, created_at, updated_at, completed_at
             FROM task_plans
             WHERE plan_id = ?1"
        )?;

        let mut rows = stmt.query(params![plan_id])?;

        if let Some(row) = rows.next()? {
            let mut plan = TaskPlan {
                plan_id: row.get(0)?,
                user_id: row.get(1)?,
                source: row.get(2)?,
                goal: row.get(3)?,
                subtasks: Vec::new(),
                current_step: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
                completed_at: row.get(7)?,
            };

            // Load subtasks
            drop(rows);
            drop(stmt);

            let mut subtask_stmt = conn.prepare(
                "SELECT subtask_id, description, tool_name, tool_args, depends_on,
                        expected_outcome, actual_outcome, status, error_message,
                        retry_count, max_retries
                 FROM subtasks
                 WHERE plan_id = ?1
                 ORDER BY subtask_id"
            )?;

            let subtask_iter = subtask_stmt.query_map(params![plan_id], |row| {
                let depends_on_json: String = row.get(4)?;
                let depends_on: Vec<usize> = serde_json::from_str(&depends_on_json).unwrap_or_default();

                Ok(SubTask {
                    id: row.get(0)?,
                    description: row.get(1)?,
                    tool_name: row.get(2)?,
                    tool_args: row.get(3)?,
                    depends_on,
                    expected_outcome: row.get(5)?,
                    actual_outcome: row.get(6)?,
                    status: TaskStatus::from_string(&row.get::<_, String>(7)?),
                    error_message: row.get(8)?,
                    retry_count: row.get(9)?,
                    max_retries: row.get(10)?,
                })
            })?;

            for subtask_result in subtask_iter {
                plan.subtasks.push(subtask_result?);
            }

            Ok(Some(plan))
        } else {
            Ok(None)
        }
    }

    /// Get all active plans for a user
    pub fn get_user_plans(&self, user_id: &str, include_completed: bool) -> Result<Vec<TaskPlan>> {
        let conn = self.conn.lock().unwrap();

        let query = if include_completed {
            "SELECT plan_id FROM task_plans WHERE user_id = ?1 ORDER BY created_at DESC"
        } else {
            "SELECT plan_id FROM task_plans WHERE user_id = ?1 AND completed_at IS NULL ORDER BY created_at DESC"
        };

        let mut stmt = conn.prepare(query)?;
        let plan_ids: Vec<String> = stmt
            .query_map(params![user_id], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .collect();

        drop(stmt);
        drop(conn);

        let mut plans = Vec::new();
        for plan_id in plan_ids {
            if let Some(plan) = self.load_plan(&plan_id)? {
                plans.push(plan);
            }
        }

        Ok(plans)
    }

    /// Delete old completed plans
    pub fn cleanup_old_plans(&self, days: i64) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let cutoff = Utc::now() - chrono::Duration::days(days);
        let cutoff_str = cutoff.to_rfc3339();

        let deleted = conn.execute(
            "DELETE FROM task_plans
             WHERE completed_at IS NOT NULL
             AND completed_at < ?1",
            params![cutoff_str],
        )?;

        if deleted > 0 {
            println!("🗑️  Cleaned up {} old plans (older than {} days)", deleted, days);
        }

        Ok(deleted)
    }
}

/// Plan generation response structure
#[derive(Debug, Serialize, Deserialize)]
pub struct PlanGenerationResponse {
    pub subtasks: Vec<SubTaskSpec>,
    pub reasoning: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubTaskSpec {
    pub id: usize,
    pub description: String,
    pub tool_name: Option<String>,
    pub tool_args: Option<String>,
    pub depends_on: Vec<usize>,
    pub expected_outcome: String,
}

/// Generate a task plan using LLM
pub async fn generate_plan<T: AiProvider>(
    goal: &str,
    context: &str,
    available_tools: &[String],
    llm: &T,
    model: &str,
) -> Result<TaskPlan, Box<dyn std::error::Error>> {
    let tools_list = available_tools.join(", ");

    let planning_prompt = format!(
        r#"You are a task planning expert. Break down the following goal into a sequence of concrete, actionable subtasks.

GOAL: {}

AVAILABLE CONTEXT:
{}

AVAILABLE TOOLS:
{}

OUTPUT FORMAT (JSON only, no other text):
{{
  "subtasks": [
    {{
      "id": 1,
      "description": "Clear description of what to do",
      "tool_name": "tool_to_use" or null,
      "tool_args": "JSON string of arguments" or null,
      "depends_on": [list of subtask IDs that must complete first],
      "expected_outcome": "What success looks like"
    }}
  ],
  "reasoning": "Brief explanation of the plan"
}}

RULES:
1. Break complex tasks into simple, atomic subtasks
2. Identify dependencies between subtasks (use depends_on field)
3. Be specific - avoid vague descriptions
4. First subtask should have depends_on: []
5. Each subtask should have a clear success criterion
6. Use available tools when appropriate
7. Maximum 10 subtasks
8. Think step-by-step

Generate the plan:"#,
        goal, context, tools_list
    );

    let response = llm.send_chat(ChatRequest {
        model: model.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: planning_prompt,
        }],
        stream: false,
    }).await?;

    // Extract JSON from response
    let content = &response.message.content;
    let json_start = content.find('{').ok_or("No JSON found in response")?;
    let json_end = content.rfind('}').ok_or("No JSON found in response")? + 1;
    let json_str = &content[json_start..json_end];

    let plan_response: PlanGenerationResponse = serde_json::from_str(json_str)
        .map_err(|e| format!("Failed to parse plan JSON: {}", e))?;

    // Create TaskPlan from response
    let plan_id = format!("plan_{}_{}", Utc::now().timestamp(), uuid::Uuid::new_v4());
    let mut plan = TaskPlan::new(
        plan_id,
        "system".to_string(),
        "generated".to_string(),
        goal.to_string(),
    );

    for spec in plan_response.subtasks {
        let subtask = SubTask {
            id: spec.id,
            description: spec.description,
            tool_name: spec.tool_name,
            tool_args: spec.tool_args,
            depends_on: spec.depends_on,
            expected_outcome: spec.expected_outcome,
            actual_outcome: None,
            status: TaskStatus::Pending,
            error_message: None,
            retry_count: 0,
            max_retries: 3,
        };
        plan.add_subtask(subtask);
    }

    println!("📋 Generated plan with {} subtasks", plan.subtasks.len());
    println!("💡 Reasoning: {}", plan_response.reasoning);

    Ok(plan)
}

/// Refine a plan when a subtask fails
pub async fn refine_plan<T: AiProvider>(
    plan: &TaskPlan,
    failed_subtask_id: usize,
    error_message: &str,
    llm: &T,
    model: &str,
) -> Result<Vec<SubTask>, Box<dyn std::error::Error>> {
    let failed_subtask = plan.subtasks.iter()
        .find(|st| st.id == failed_subtask_id)
        .ok_or("Failed subtask not found")?;

    let plan_summary = plan.subtasks.iter()
        .map(|st| format!("  [{}] {}: {} (Status: {:?})",
            st.id, st.description, st.expected_outcome, st.status))
        .collect::<Vec<_>>()
        .join("\n");

    let refinement_prompt = format!(
        r#"A task plan has encountered a failure. Suggest how to fix it.

ORIGINAL GOAL: {}

CURRENT PLAN:
{}

FAILED SUBTASK:
ID: {}
Description: {}
Error: {}

OUTPUT FORMAT (JSON only):
{{
  "replacement_subtasks": [
    {{
      "id": <unique_id>,
      "description": "...",
      "tool_name": "..." or null,
      "tool_args": "..." or null,
      "depends_on": [...],
      "expected_outcome": "..."
    }}
  ],
  "reasoning": "Why this approach will work"
}}

RULES:
1. Provide alternative subtask(s) to replace the failed one
2. Keep the same dependencies structure
3. Learn from the error - don't repeat the same approach
4. Be more specific if the original was vague
5. Break down further if the subtask was too complex
6. Maintain sequential IDs (use {} for replacements)

Generate the refinement:"#,
        plan.goal,
        plan_summary,
        failed_subtask.id,
        failed_subtask.description,
        error_message,
        failed_subtask_id
    );

    let response = llm.send_chat(ChatRequest {
        model: model.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: refinement_prompt,
        }],
        stream: false,
    }).await?;

    let content = &response.message.content;
    let json_start = content.find('{').ok_or("No JSON found in response")?;
    let json_end = content.rfind('}').ok_or("No JSON found in response")? + 1;
    let json_str = &content[json_start..json_end];

    #[derive(Deserialize)]
    struct RefinementResponse {
        replacement_subtasks: Vec<SubTaskSpec>,
        reasoning: String,
    }

    let refinement: RefinementResponse = serde_json::from_str(json_str)
        .map_err(|e| format!("Failed to parse refinement JSON: {}", e))?;

    println!("🔧 Plan refinement: {}", refinement.reasoning);

    let replacement_subtasks: Vec<SubTask> = refinement.replacement_subtasks
        .into_iter()
        .map(|spec| SubTask {
            id: spec.id,
            description: spec.description,
            tool_name: spec.tool_name,
            tool_args: spec.tool_args,
            depends_on: spec.depends_on,
            expected_outcome: spec.expected_outcome,
            actual_outcome: None,
            status: TaskStatus::Pending,
            error_message: None,
            retry_count: 0,
            max_retries: 3,
        })
        .collect();

    Ok(replacement_subtasks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_plan_creation() {
        let mut plan = TaskPlan::new(
            "plan_123".to_string(),
            "user_456".to_string(),
            "cli".to_string(),
            "Download and summarize research papers".to_string(),
        );

        let mut task1 = SubTask::new(1, "Search for papers".to_string());
        task1.expected_outcome = "List of paper URLs".to_string();

        let mut task2 = SubTask::new(2, "Download papers".to_string());
        task2.depends_on = vec![1];
        task2.expected_outcome = "PDF files saved".to_string();

        let mut task3 = SubTask::new(3, "Summarize papers".to_string());
        task3.depends_on = vec![2];
        task3.expected_outcome = "Summary document created".to_string();

        plan.add_subtask(task1);
        plan.add_subtask(task2);
        plan.add_subtask(task3);

        assert_eq!(plan.subtasks.len(), 3);
        assert_eq!(plan.progress_percentage(), 0.0);

        // Test next executable task
        let next = plan.get_next_executable_task();
        assert!(next.is_some());
        assert_eq!(next.unwrap().id, 1);

        // Mark task 1 as completed
        plan.update_subtask_status(1, TaskStatus::Completed, Some("Found 5 papers".to_string()), None);
        assert!((plan.progress_percentage() - 33.33333).abs() < 0.01);

        // Now task 2 should be executable
        let next = plan.get_next_executable_task();
        assert!(next.is_some());
        assert_eq!(next.unwrap().id, 2);
    }

    #[test]
    fn test_planner_database() {
        let db = PlannerDatabase::new(":memory:").unwrap();

        let mut plan = TaskPlan::new(
            "test_plan".to_string(),
            "test_user".to_string(),
            "cli".to_string(),
            "Test goal".to_string(),
        );

        let task1 = SubTask::new(1, "Task 1".to_string());
        let mut task2 = SubTask::new(2, "Task 2".to_string());
        task2.depends_on = vec![1];

        plan.add_subtask(task1);
        plan.add_subtask(task2);

        // Save plan
        db.save_plan(&plan).unwrap();

        // Load plan
        let loaded = db.load_plan("test_plan").unwrap();
        assert!(loaded.is_some());

        let loaded_plan = loaded.unwrap();
        assert_eq!(loaded_plan.plan_id, "test_plan");
        assert_eq!(loaded_plan.subtasks.len(), 2);
        assert_eq!(loaded_plan.subtasks[1].depends_on, vec![1]);
    }
}
