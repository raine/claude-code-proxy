use serde_json::Value;

use crate::anthropic::schema::MessagesRequest;

#[derive(Debug)]
pub enum ContentBlock {
    Text {
        text: String,
    },
    Image {
        source: ImageSource,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        tool_use_id: String,
        content: Value,
        is_error: Option<bool>,
    },
    Thinking {
        thinking: String,
        signature: Option<String>,
    },
}

#[derive(Debug)]
pub struct ImageSource {
    pub media_type: String,
    pub data: String,
    pub source_type: String,
}

pub fn flatten_system_text(system_val: Option<&Value>) -> Option<String> {
    let system = system_val?;
    let texts: Vec<String> = match system {
        Value::String(s) => vec![s.clone()],
        Value::Array(arr) => arr
            .iter()
            .filter_map(|b| {
                let text = b.get("text").and_then(|v| v.as_str())?;
                if text.starts_with("x-anthropic-billing-header:") {
                    None
                } else {
                    Some(text.to_string())
                }
            })
            .collect(),
        _ => return None,
    };
    if texts.is_empty() {
        None
    } else {
        Some(texts.join("\n\n"))
    }
}

pub fn parallel_tool_calls(req: &MessagesRequest) -> Option<bool> {
    req.extra
        .get("tool_choice")
        .and_then(Value::as_object)
        .and_then(|choice| choice.get("disable_parallel_tool_use"))
        .and_then(Value::as_bool)
        .map(|disabled| !disabled)
}

pub fn read_effort(req: &MessagesRequest) -> Result<Option<&str>, anyhow::Error> {
    read_effort_with_allowed(req, &["low", "medium", "high", "xhigh", "max"])
}

pub fn read_effort_with_allowed<'a>(
    req: &'a MessagesRequest,
    allowed: &[&str],
) -> Result<Option<&'a str>, anyhow::Error> {
    let output_config = match req.extra.get("output_config") {
        Some(Value::Object(m)) => m,
        _ => return Ok(None),
    };
    match output_config.get("effort") {
        Some(Value::String(s)) => {
            if allowed.contains(&s.as_str()) {
                Ok(Some(s.as_str()))
            } else {
                anyhow::bail!("Invalid output_config.effort: {s}")
            }
        }
        _ => Ok(None),
    }
}

const CLAUDE_FORK_AWAY_SUMMARY_MARKER: &str =
    "The user stepped away and is coming back. Recap in under 40 words";
const CLAUDE_FORK_PROMPT_SUGGESTION_MARKER: &str =
    "[SUGGESTION MODE: Suggest what the user might naturally type next into Claude Code.]";
const CLAUDE_FORK_AGENT_SUMMARY_MARKER: &str =
    "most recent action in 3-5 words using present tense (-ing).";
const CLAUDE_FORK_RENAME_MARKER: &str = "Generate a short kebab-case name (2-4 words) that captures the main topic of this conversation.";
const CLAUDE_FORK_SIDE_QUESTION_MARKER: &str =
    "This is a one-off response - there will be no follow-up turns";
const CLAUDE_FORK_EXTRACT_MEMORIES_MARKER: &str =
    "You are now acting as the memory extraction subagent.";
const CLAUDE_FORK_AUTO_DREAM_MARKER: &str = "# Dream: Memory Consolidation";

const CLAUDE_EPHEMERAL_FORK_MARKERS: &[(&str, &str)] = &[
    (CLAUDE_FORK_AWAY_SUMMARY_MARKER, "fork:away_summary"),
    (
        CLAUDE_FORK_PROMPT_SUGGESTION_MARKER,
        "fork:prompt_suggestion",
    ),
    (CLAUDE_FORK_AGENT_SUMMARY_MARKER, "fork:agent_summary"),
    (CLAUDE_FORK_RENAME_MARKER, "fork:rename"),
    (CLAUDE_FORK_SIDE_QUESTION_MARKER, "fork:side_question"),
    (CLAUDE_FORK_EXTRACT_MEMORIES_MARKER, "fork:extract_memories"),
    (CLAUDE_FORK_AUTO_DREAM_MARKER, "fork:auto_dream"),
];

fn match_claude_ephemeral_fork_text(text: &str) -> Option<&'static str> {
    CLAUDE_EPHEMERAL_FORK_MARKERS
        .iter()
        .find(|(marker, _)| text.contains(marker))
        .map(|(_, label)| *label)
}

/// The Claude Code background fork named by a fork marker in one message's
/// text, whether the content is a plain string or text blocks.
pub(crate) fn claude_ephemeral_fork_in_content(content: &Value) -> Option<&'static str> {
    match content {
        Value::String(text) => match_claude_ephemeral_fork_text(text),
        Value::Array(blocks) => blocks.iter().rev().find_map(|block| {
            (block.get("type").and_then(Value::as_str) == Some("text"))
                .then(|| block.get("text").and_then(Value::as_str))
                .flatten()
                .and_then(match_claude_ephemeral_fork_text)
        }),
        _ => None,
    }
}

/// Identifies Claude Code background/ephemeral forks (`away_summary`,
/// `prompt_suggestion`, `agent_summary`, `rename`, `side_question` `/btw`,
/// `extract_memories`, `auto_dream`). Claude Code sends them under the main
/// session ID with the main thread's (or a subagent's) transcript, so a
/// provider that keeps per-session state must keep them out of it.
///
/// A fork carries its instruction in the final user message (trailing
/// `system` hook messages are skipped, as for compaction detection). Earlier
/// user messages are main-thread history, so a marker quoted there must not
/// turn every later main turn into a fork.
pub(crate) fn claude_background_fork_label(request: &MessagesRequest) -> Option<&'static str> {
    request
        .messages
        .iter()
        .rev()
        .find(|message| message.role != "system")
        .filter(|message| message.role == "user")
        .and_then(|message| claude_ephemeral_fork_in_content(&message.content))
}

pub fn normalize_content(content: &Value, missing_tool_input: Value) -> Vec<ContentBlock> {
    match content {
        Value::String(s) => {
            vec![ContentBlock::Text { text: s.clone() }]
        }
        Value::Array(arr) => {
            let mut blocks = Vec::new();
            for item in arr {
                if let Some(block) = parse_content_block(item, missing_tool_input.clone()) {
                    blocks.push(block);
                }
            }
            blocks
        }
        _ => Vec::new(),
    }
}

pub fn image_source_to_url(source: &ImageSource) -> String {
    if source.source_type == "url" {
        source.data.clone()
    } else {
        format!("data:{};base64,{}", source.media_type, source.data)
    }
}

pub fn image_block_to_url(block: &Value) -> String {
    let source_type = block
        .get("source")
        .and_then(|s| s.get("type"))
        .and_then(|v| v.as_str())
        .unwrap_or("base64");
    if source_type == "url" {
        block
            .get("source")
            .and_then(|s| s.get("url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    } else {
        let media_type = block
            .get("source")
            .and_then(|s| s.get("media_type"))
            .and_then(|v| v.as_str())
            .unwrap_or("image/png");
        let data = block
            .get("source")
            .and_then(|s| s.get("data"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        format!("data:{media_type};base64,{data}")
    }
}

fn parse_content_block(value: &Value, missing_tool_input: Value) -> Option<ContentBlock> {
    let kind = value.get("type").and_then(|v| v.as_str())?;
    match kind {
        "text" => {
            let text = value
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Some(ContentBlock::Text { text })
        }
        "image" => {
            let source = value.get("source")?;
            let media_type = source
                .get("media_type")
                .and_then(|v| v.as_str())
                .unwrap_or("image/png")
                .to_string();
            let source_type = source
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("base64")
                .to_string();
            let data = if source_type == "url" {
                source.get("url").and_then(|v| v.as_str()).unwrap_or("")
            } else {
                source.get("data").and_then(|v| v.as_str()).unwrap_or("")
            }
            .to_string();
            Some(ContentBlock::Image {
                source: ImageSource {
                    media_type,
                    data,
                    source_type,
                },
            })
        }
        "tool_use" => {
            let id = value
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let name = value
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let input = value.get("input").cloned().unwrap_or(missing_tool_input);
            Some(ContentBlock::ToolUse { id, name, input })
        }
        "tool_result" => {
            let tool_use_id = value
                .get("tool_use_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let content = value
                .get("content")
                .cloned()
                .unwrap_or(Value::String(String::new()));
            let is_error = value.get("is_error").and_then(|v| v.as_bool());
            Some(ContentBlock::ToolResult {
                tool_use_id,
                content,
                is_error,
            })
        }
        "thinking" => {
            let thinking = value
                .get("thinking")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let signature = value
                .get("signature")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            Some(ContentBlock::Thinking {
                thinking,
                signature,
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn claude_background_fork_label_matches_all_seven_claude_code_forks() {
        let cases = [
            (
                "away_summary",
                json!(
                    "The user stepped away and is coming back. Recap in under 40 words what we were working on."
                ),
                "fork:away_summary",
            ),
            (
                "prompt_suggestion",
                json!([{"type": "text", "text": "[SUGGESTION MODE: Suggest what the user might naturally type next into Claude Code.]"}]),
                "fork:prompt_suggestion",
            ),
            (
                "agent_summary",
                json!("Describe your most recent action in 3-5 words using present tense (-ing)."),
                "fork:agent_summary",
            ),
            (
                "rename",
                json!(
                    "Generate a short kebab-case name (2-4 words) that captures the main topic of this conversation."
                ),
                "fork:rename",
            ),
            (
                "side_question_inside_system_reminder",
                json!([
                    {"type": "text", "text": "<system-reminder>\nThis is a one-off response - there will be no follow-up turns\n</system-reminder>\nWhat port does it use?"}
                ]),
                "fork:side_question",
            ),
            (
                "extract_memories",
                json!(
                    "You are now acting as the memory extraction subagent. Update durable notes."
                ),
                "fork:extract_memories",
            ),
            (
                "auto_dream",
                json!("# Dream: Memory Consolidation\n\nSynthesize recent session logs."),
                "fork:auto_dream",
            ),
        ];

        for (label, content, expected) in cases {
            let req: MessagesRequest = serde_json::from_value(json!({
                "model": "gpt-6.1-sol",
                "messages": [
                    {"role": "user", "content": "main turn"},
                    {"role": "assistant", "content": "main reply"},
                    {"role": "user", "content": content}
                ],
                "system": "You are Claude Code."
            }))
            .unwrap();
            assert_eq!(
                claude_background_fork_label(&req),
                Some(expected),
                "fork case {label} failed"
            );
        }
    }
}
