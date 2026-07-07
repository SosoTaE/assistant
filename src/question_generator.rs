use serde::{Serialize, Deserialize};
use crate::models::{ChatRequest, Message};
use crate::providers::ai_trait::AiProvider;
use crate::providers::agent_memory_client::AgentMemoryClient;

/// Represents a question that needs to be asked to the user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub question_text: String,
    pub context: String,           // Why we need this information
    pub search_keywords: Vec<String>,  // Keywords to search in memory
    pub required: bool,            // Is this a blocking question?
    pub default_value: Option<String>,
}

/// Response from question generation
#[derive(Debug, Serialize, Deserialize)]
pub struct QuestionGenerationResponse {
    pub questions: Vec<QuestionSpec>,
    pub reasoning: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestionSpec {
    pub question_text: String,
    pub context: String,
    pub search_keywords: Vec<String>,
    pub required: bool,
    pub default_value: Option<String>,
}

/// Generate questions for missing information
pub async fn generate_questions<T: AiProvider>(
    user_request: &str,
    task_description: &str,
    available_context: &str,
    llm: &T,
    model: &str,
) -> Result<Vec<Question>, anyhow::Error> {
    let question_prompt = format!(
        r#"You are an intelligent assistant that identifies missing information needed to complete a task.

USER REQUEST: {}

TASK TO PERFORM: {}

AVAILABLE CONTEXT/INFORMATION:
{}

Your job is to identify what information is MISSING that's needed to complete this task successfully.

OUTPUT FORMAT (JSON only, no other text):
{{
  "questions": [
    {{
      "question_text": "Clear, specific question to ask the user",
      "context": "Why this information is needed",
      "search_keywords": ["keyword1", "keyword2"],
      "required": true/false,
      "default_value": "optional default if not required"
    }}
  ],
  "reasoning": "Brief explanation of what's missing"
}}

RULES:
1. ONLY ask for information that is ABSOLUTELY NECESSARY
2. Be SPECIFIC - don't ask vague questions
3. Provide context so user understands WHY you need it
4. Include search keywords that might find this info in memory
5. Mark as required=true only if task CANNOT proceed without it
6. If everything needed is available, return empty questions array
7. Maximum 5 questions
8. Prioritize most critical information first

EXAMPLES:

Example 1 - Send Telegram Message:
User Request: "Send a message to John on Telegram"
Missing: Telegram chat ID or username for John
Question: {{
  "question_text": "What is John's Telegram username or chat ID?",
  "context": "I need this to identify the correct recipient on Telegram",
  "search_keywords": ["John", "Telegram", "username", "chat_id", "contact"],
  "required": true,
  "default_value": null
}}

Example 2 - Email with Attachment:
User Request: "Email the report to the team"
Missing: Team email addresses, which report
Question 1: {{
  "question_text": "Which report should I send?",
  "context": "I need to know the specific file or report name",
  "search_keywords": ["report", "document", "file", "latest"],
  "required": true,
  "default_value": null
}}
Question 2: {{
  "question_text": "What are the team members' email addresses?",
  "context": "I need the recipient email addresses",
  "search_keywords": ["team", "email", "address", "colleagues"],
  "required": true,
  "default_value": null
}}

Example 3 - Everything Available:
User Request: "Check the weather"
Available: Location from previous context
Result: {{
  "questions": [],
  "reasoning": "No additional information needed - can check weather for user's location"
}}

Now generate questions for the current task:"#,
        user_request, task_description, available_context
    );

    let response = llm.send_chat(ChatRequest {
        model: model.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: question_prompt,
        }],
        stream: false,
    }).await
        .map_err(|e| anyhow::anyhow!("LLM call failed: {}", e))?;

    // Extract JSON from response
    let content = &response.message.content;
    let json_start = content.find('{').ok_or_else(|| anyhow::anyhow!("No JSON found in response"))?;
    let json_end = content.rfind('}').ok_or_else(|| anyhow::anyhow!("No JSON found in response"))? + 1;
    let json_str = &content[json_start..json_end];

    let question_response: QuestionGenerationResponse = serde_json::from_str(json_str)
        .map_err(|e| anyhow::anyhow!("Failed to parse questions JSON: {}", e))?;

    println!("🤔 Question Generation: {}", question_response.reasoning);

    let questions: Vec<Question> = question_response.questions
        .into_iter()
        .map(|spec| Question {
            question_text: spec.question_text,
            context: spec.context,
            search_keywords: spec.search_keywords,
            required: spec.required,
            default_value: spec.default_value,
        })
        .collect();

    if questions.is_empty() {
        println!("✅ All required information available");
    } else {
        println!("❓ Generated {} questions", questions.len());
        for (i, q) in questions.iter().enumerate() {
            println!("  {}. {} {}", i + 1, q.question_text,
                if q.required { "(REQUIRED)" } else { "(optional)" });
        }
    }

    Ok(questions)
}

/// Search memory for answers to questions using agent_memory
pub async fn search_answers_in_memory(
    questions: &[Question],
    memory: &AgentMemoryClient,
    association_depth: usize,
) -> Vec<(usize, Option<String>)> {
    let mut answers = Vec::new();

    for (idx, question) in questions.iter().enumerate() {
        println!("🔍 Searching memory for: {}", question.question_text);

        // Try searching with each keyword
        let mut found_answer: Option<String> = None;

        for keyword in &question.search_keywords {
            match memory.query(keyword, association_depth, None, None).await {
                Ok(memories) => {
                    if !memories.is_empty() {
                        // Format memories as text
                        let results_text = memories.iter()
                            .map(|m| m.text.clone())
                            .collect::<Vec<_>>()
                            .join("\n");

                        // Check if we got meaningful results
                        if results_text.len() > 20 {
                            println!("  ✓ Found {} results for keyword '{}'", memories.len(), keyword);
                            found_answer = Some(results_text);
                            break;
                        }
                    }
                }
                Err(e) => {
                    eprintln!("  ⚠️ Search error for '{}': {}", keyword, e);
                }
            }
        }

        if let Some(answer) = &found_answer {
            println!("  📝 Answer found in memory: {}",
                answer.chars().take(100).collect::<String>());
        } else {
            println!("  ❌ No answer found in memory");
        }

        answers.push((idx, found_answer));
    }

    answers
}

/// Filter questions that still need to be asked (no answer in memory)
pub fn filter_unanswered_questions(
    questions: Vec<Question>,
    memory_answers: &[(usize, Option<String>)],
) -> (Vec<Question>, Vec<(Question, String)>) {
    let mut unanswered = Vec::new();
    let mut answered = Vec::new();

    for (idx, question) in questions.into_iter().enumerate() {
        if let Some((_, Some(answer))) = memory_answers.iter().find(|(i, _)| *i == idx) {
            answered.push((question, answer.clone()));
        } else {
            unanswered.push(question);
        }
    }

    (unanswered, answered)
}

/// Format questions for user
pub fn format_questions_for_user(questions: &[Question]) -> String {
    if questions.is_empty() {
        return String::new();
    }

    let mut output = String::from("❓ I need some information to proceed:\n\n");

    for (i, question) in questions.iter().enumerate() {
        output.push_str(&format!("{}. {}\n", i + 1, question.question_text));
        output.push_str(&format!("   💡 Why: {}\n", question.context));

        if let Some(default) = &question.default_value {
            output.push_str(&format!("   (Default: {})\n", default));
        }

        if !question.required {
            output.push_str("   (Optional - can skip)\n");
        }

        output.push('\n');
    }

    output.push_str("Please provide the answers, or type 'skip' for optional questions.\n");

    output
}

/// Store user answers in memory using agent_memory
pub async fn store_answers_in_memory(
    questions: &[Question],
    answers: &[String],
    memory: &AgentMemoryClient,
) -> Result<(), anyhow::Error> {
    let mut facts_to_store = Vec::new();

    for (question, answer) in questions.iter().zip(answers.iter()) {
        if answer.trim().is_empty() || answer.trim().to_lowercase() == "skip" {
            continue;
        }

        // Store as fact in memory
        let fact = format!(
            "Q: {}\nA: {}\nContext: {}",
            question.question_text,
            answer,
            question.context
        );

        facts_to_store.push(fact);
    }

    if !facts_to_store.is_empty() {
        memory.store(facts_to_store.clone(), None).await?;
        for fact in facts_to_store {
            println!("💾 Stored answer in memory: {}", fact.chars().take(50).collect::<String>());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_question_filtering() {
        let questions = vec![
            Question {
                question_text: "What is John's email?".to_string(),
                context: "Need recipient".to_string(),
                search_keywords: vec!["John".to_string(), "email".to_string()],
                required: true,
                default_value: None,
            },
            Question {
                question_text: "What time?".to_string(),
                context: "Need timing".to_string(),
                search_keywords: vec!["time".to_string()],
                required: false,
                default_value: Some("now".to_string()),
            },
        ];

        let memory_answers = vec![
            (0, Some("john@example.com".to_string())),
            (1, None),
        ];

        let (unanswered, answered) = filter_unanswered_questions(questions, &memory_answers);

        assert_eq!(unanswered.len(), 1);
        assert_eq!(answered.len(), 1);
        assert_eq!(unanswered[0].question_text, "What time?");
        assert_eq!(answered[0].1, "john@example.com");
    }

    #[test]
    fn test_format_questions() {
        let questions = vec![
            Question {
                question_text: "What is your email?".to_string(),
                context: "For notifications".to_string(),
                search_keywords: vec!["email".to_string()],
                required: true,
                default_value: None,
            },
        ];

        let formatted = format_questions_for_user(&questions);
        assert!(formatted.contains("What is your email?"));
        assert!(formatted.contains("For notifications"));
    }
}
