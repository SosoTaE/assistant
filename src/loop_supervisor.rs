/// AI Supervisor: a second, cheap model that watches the ReAct loop
/// and sends a stop signal when the agent repeats work or loops semantically.
///
/// Complements the rule-based LoopDetector: rules catch exact/similar repeats,
/// the supervisor catches "same meaning, different wording" repeats that
/// slip past token similarity.
use serde::Deserialize;
use crate::models::{ChatRequest, Message};
use crate::providers::ai_trait::AiProvider;
use crate::json_fixer::JsonFixer;

#[derive(Debug, Deserialize)]
pub struct SupervisorVerdict {
    pub action: String, // "continue" | "stop"
    #[serde(default)]
    pub reason: String,
}

impl SupervisorVerdict {
    pub fn is_stop(&self) -> bool {
        self.action.eq_ignore_ascii_case("stop")
    }
}

/// Ask the supervisor model whether the agent should proceed with the next command.
///
/// Returns a verdict; on any failure the caller should fail open (allow execution)
/// so a supervisor outage never blocks real work.
pub async fn check_progress<T: AiProvider>(
    llm: &T,
    model: &str,
    user_request: &str,
    executed_commands: &[String],
    proposed_command: &str,
) -> Result<SupervisorVerdict, anyhow::Error> {
    let history = executed_commands
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{}. {}", i + 1, c))
        .collect::<Vec<_>>()
        .join("\n");

    let prompt = format!(
        r#"You are a supervisor watching an autonomous agent execute a task. Your only job is to detect when the agent is stuck in a loop or repeating work that is already done.

USER REQUEST:
{user_request}

COMMANDS ALREADY EXECUTED SUCCESSFULLY (in order):
{history}

THE AGENT NOW WANTS TO EXECUTE:
{proposed_command}

Signs the agent is looping (answer "stop"):
- The new command does essentially the same thing as a previous command, even with different wording (e.g. sends the same answer to the same recipient again)
- The user's request is already fulfilled by the executed commands
- The new command adds nothing new toward the user's request

If the new command makes genuine progress, answer "continue".

Respond with ONLY this JSON, nothing else:
{{"action": "continue" or "stop", "reason": "one short sentence"}}"#
    );

    let response = llm
        .send_chat(ChatRequest {
            model: model.to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt,
            }],
            stream: false,
        })
        .await
        .map_err(|e| anyhow::anyhow!("Supervisor LLM call failed: {}", e))?;

    let value = JsonFixer::fix_and_parse(&response.message.content)
        .map_err(|e| anyhow::anyhow!("Supervisor returned unparseable JSON: {}", e))?;

    let verdict: SupervisorVerdict = serde_json::from_value(value)
        .map_err(|e| anyhow::anyhow!("Supervisor verdict has wrong shape: {}", e))?;

    Ok(verdict)
}
