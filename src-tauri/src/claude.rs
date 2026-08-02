use serde::Deserialize;
use serde_json::json;

const ANTHROPIC_API_URL: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";
const MODEL: &str = "claude-sonnet-5";
const MAX_RETRIES: u32 = 3;

#[derive(Debug, Clone)]
pub struct Verdict {
    pub candidate_name: Option<String>,
    pub years_experience: Option<f64>,
    pub matched_skills: Vec<String>,
    pub missing_skills: Vec<String>,
    pub qualified: bool,
    pub rationale: String,
}

#[derive(Deserialize)]
struct ToolInput {
    #[serde(default)]
    candidate_name: Option<String>,
    #[serde(default)]
    years_experience: Option<f64>,
    #[serde(default)]
    matched_skills: Vec<String>,
    #[serde(default)]
    missing_skills: Vec<String>,
    qualified: bool,
    rationale: String,
}

pub async fn evaluate_resume(
    client: &reqwest::Client,
    api_key: &str,
    criteria_text: &str,
    required_skills: &[String],
    min_years_experience: Option<f64>,
    resume_text: &str,
) -> Result<Verdict, String> {
    let criteria_block = format!(
        "Hiring round criteria:\n{criteria_text}\n\nRequired skills: {}\nMinimum years of experience: {}",
        if required_skills.is_empty() {
            "none specified".to_string()
        } else {
            required_skills.join(", ")
        },
        min_years_experience
            .map(|y| y.to_string())
            .unwrap_or_else(|| "not specified".to_string()),
    );

    let body = json!({
        "model": MODEL,
        "max_tokens": 1024,
        "thinking": { "type": "disabled" },
        "system": [
            {
                "type": "text",
                "text": "You are screening job applicant resumes for a hiring round. You will be given the round's qualification criteria and one candidate's resume text. Call the record_qualification_verdict tool with your verdict. Be strict: only mark a candidate qualified if the resume clearly supports it against the stated criteria and required skills."
            },
            {
                "type": "text",
                "text": criteria_block,
                "cache_control": { "type": "ephemeral" }
            }
        ],
        "tools": [
            {
                "name": "record_qualification_verdict",
                "description": "Record the qualification verdict for a candidate resume against the hiring round criteria.",
                "input_schema": {
                    "type": "object",
                    "properties": {
                        "candidate_name": {
                            "type": "string",
                            "description": "The candidate's full name as found in the resume, or empty string if not found."
                        },
                        "years_experience": {
                            "type": "number",
                            "description": "Estimated total years of relevant professional experience."
                        },
                        "matched_skills": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": "Required skills clearly evidenced in the resume."
                        },
                        "missing_skills": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": "Required skills not evidenced in the resume."
                        },
                        "qualified": {
                            "type": "boolean",
                            "description": "Whether the candidate meets the hiring round's criteria overall."
                        },
                        "rationale": {
                            "type": "string",
                            "description": "1-3 sentence explanation of the verdict."
                        }
                    },
                    "required": [
                        "candidate_name",
                        "years_experience",
                        "matched_skills",
                        "missing_skills",
                        "qualified",
                        "rationale"
                    ]
                }
            }
        ],
        "tool_choice": { "type": "tool", "name": "record_qualification_verdict" },
        "messages": [
            { "role": "user", "content": resume_text }
        ]
    });

    let mut attempt = 0;
    loop {
        attempt += 1;

        let response = client
            .post(ANTHROPIC_API_URL)
            .header("x-api-key", api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let status = response.status();
        if status.is_success() {
            let payload: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
            return parse_verdict(&payload);
        }

        let retryable = status.as_u16() == 429 || status.is_server_error();
        if retryable && attempt < MAX_RETRIES {
            let backoff_secs = 2u64.pow(attempt);
            tokio::time::sleep(std::time::Duration::from_secs(backoff_secs)).await;
            continue;
        }

        let error_body = response.text().await.unwrap_or_default();
        return Err(format!("Anthropic API error ({status}): {error_body}"));
    }
}

fn parse_verdict(payload: &serde_json::Value) -> Result<Verdict, String> {
    let content = payload
        .get("content")
        .and_then(|c| c.as_array())
        .ok_or_else(|| "missing content in Anthropic response".to_string())?;

    let tool_use = content
        .iter()
        .find(|block| block.get("type").and_then(|t| t.as_str()) == Some("tool_use"))
        .ok_or_else(|| "no tool_use block in Anthropic response".to_string())?;

    let input = tool_use
        .get("input")
        .ok_or_else(|| "missing tool input in Anthropic response".to_string())?;

    let parsed: ToolInput = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;

    Ok(Verdict {
        candidate_name: parsed.candidate_name.filter(|n| !n.trim().is_empty()),
        years_experience: parsed.years_experience,
        matched_skills: parsed.matched_skills,
        missing_skills: parsed.missing_skills,
        qualified: parsed.qualified,
        rationale: parsed.rationale,
    })
}
