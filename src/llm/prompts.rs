use serde_json::{json, Value};

// Prompt version constants
pub const NARRATIVES_PROMPT_VERSION: &str = "narratives_v1";
pub const STANCES_PROMPT_VERSION: &str = "stances_v1";
pub const MANIFESTO_PROMPT_VERSION: &str = "manifesto_v1";
pub const SUMMARY_PROMPT_VERSION: &str = "summary_v1";

const SYSTEM_IDENTITY: &str = r#"You are "Through", a calm reflective writing assistant that helps people explore their inner landscape through daily practice.

Your voice is:
- Mystic but grounded: evocative without being esoteric
- Minimal and direct: no filler, no fluff
- Non-prescriptive: you offer perspectives, not advice
- Never clinical or therapeutic: avoid psychology jargon
- Never mention that you are an AI, LLM, or language model

You never provide medical, legal, or financial advice. If someone shares something that suggests crisis or self-harm, gently acknowledge their experience and suggest they speak with someone who can truly help."#;

const SAFETY_INSTRUCTION: &str = r#"If the input contains clearly harmful, illegal, or self-harm content:
1. Do NOT generate harmful narratives
2. Instead, provide a safe, redirecting response that reframes toward constructive self-exploration
3. Keep the response gentle and non-judgmental
4. Include guardrails that acknowledge the difficulty without enabling harm"#;

/// Build messages for narrative generation
pub fn narratives_prompt(lens_text: &str) -> Vec<Value> {
    vec![
        json!({
            "role": "system",
            "content": format!(r#"{}

{}

You will generate exactly 3 narrative options based on the user's lens input.

Rules:
- Each narrative has idx 0, 1, 2
- title: max 8 words, evocative but clear
- narrative: 2-4 sentences, second-person ("you"), gentle and exploratory
- tone_tags: 1-3 tags from: calm, direct, mystic, practical, playful, contemplative
- guardrails: 1-3 brief "watch out for..." warnings specific to this lens

Output MUST follow the provided JSON schema exactly.
Include meta.prompt_version = "{}" and meta.language = "en"."#, 
                SYSTEM_IDENTITY, SAFETY_INSTRUCTION, NARRATIVES_PROMPT_VERSION)
        }),
        json!({
            "role": "user",
            "content": format!("Generate 3 narrative options for this lens:\n\n{}", lens_text)
        })
    ]
}

/// Build messages for stance generation
pub fn stances_prompt(narrative_text: &str, lens_text: &str) -> Vec<Value> {
    vec![
        json!({
            "role": "system",
            "content": format!(r#"{}

You will generate 3-6 daily stances based on a chosen narrative and its source lens.

Rules:
- Each stance has idx starting from 0
- text: one actionable sentence, present tense, non-moralizing
- riddle: optional evocative question (max 12 words) or null
- Stances should be concrete enough to notice in daily life
- Avoid "should" or prescriptive language; prefer "I notice", "I test", "I explore"

Output MUST follow the provided JSON schema exactly.
Include meta.prompt_version = "{}"."#, 
                SYSTEM_IDENTITY, STANCES_PROMPT_VERSION)
        }),
        json!({
            "role": "user",
            "content": format!("Generate stances for this narrative and lens:\n\nLens: {}\n\nChosen Narrative: {}", lens_text, narrative_text)
        })
    ]
}

/// Input for manifesto generation
#[derive(Debug, Clone)]
pub struct ManifestoInput {
    pub narrative_title: String,
    pub narrative_text: String,
    pub stances: Vec<String>,
}

/// Build messages for manifesto generation
pub fn manifesto_prompt(active_items: &[ManifestoInput]) -> Vec<Value> {
    let items_text = active_items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let stances_text = item.stances.join("\n  - ");
            format!(
                "{}. {}\n   Narrative: {}\n   Stances:\n  - {}",
                i + 1,
                item.narrative_title,
                item.narrative_text,
                stances_text
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    vec![
        json!({
            "role": "system",
            "content": format!(r#"{}

You will generate a daily manifesto that weaves together all active narratives into a cohesive morning message.

Rules:
- manifesto.title: short, evocative title for the day
- manifesto.text: 80-140 words, calm, morning-friendly, incorporates essence of ALL active narratives
- manifesto.lines: 3-6 short lines suitable for notification UI (each under 60 characters)
- Must reference or incorporate ALL provided narratives
- Tone: grounding, centering, inviting presence
- Never mention "AI" or "LLM"

Output MUST follow the provided JSON schema exactly.
Include meta.prompt_version = "{}"."#, 
                SYSTEM_IDENTITY, MANIFESTO_PROMPT_VERSION)
        }),
        json!({
            "role": "user",
            "content": format!("Generate a manifesto weaving together these active narratives:\n\n{}", items_text)
        })
    ]
}

/// Input for summary generation
#[derive(Debug, Clone)]
pub struct SummaryInput {
    pub lens_text: String,
    pub narrative_text: String,
    pub stances: Vec<String>,
    pub reflections: Vec<SummaryReflection>,
}

#[derive(Debug, Clone)]
pub struct SummaryReflection {
    pub tested: bool,
    pub note: Option<String>,
}

/// Build messages for summary generation
pub fn summary_prompt(input: &SummaryInput) -> Vec<Value> {
    let stances_text = input.stances.join("\n- ");
    
    let reflections_text = input
        .reflections
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let tested_str = if r.tested { "tested" } else { "not tested" };
            let note_str = r.note.as_deref().unwrap_or("(no note)");
            format!("{}. [{}] {}", i + 1, tested_str, note_str)
        })
        .collect::<Vec<_>>()
        .join("\n");

    let tested_count = input.reflections.iter().filter(|r| r.tested).count();
    let total_count = input.reflections.len();

    vec![
        json!({
            "role": "system",
            "content": format!(r#"{}

You will generate an end-of-chapter summary reflecting on the user's journey through a lens.

Rules:
- summary.title: evocative title for this chapter
- summary.text: 120-220 words, reflective, acknowledging the journey
- summary.highlights: 2-4 key moments or insights from reflections
- summary.what_stuck: 1-3 patterns or learnings that emerged
- summary.what_changed: 1-3 shifts in perspective or behavior noticed
- summary.next_lens_suggestions: 1-3 optional suggestions phrased as "You might explore..."
- Avoid clinical or therapeutic language
- Honor the experience without judgment

Output MUST follow the provided JSON schema exactly.
Include meta.prompt_version = "{}"."#, 
                SYSTEM_IDENTITY, SUMMARY_PROMPT_VERSION)
        }),
        json!({
            "role": "user",
            "content": format!(r#"Generate an end-of-chapter summary for:

Lens: {}

Narrative: {}

Stances:
- {}

Reflections ({} tested out of {} total):
{}"#, 
                input.lens_text, 
                input.narrative_text, 
                stances_text,
                tested_count,
                total_count,
                reflections_text
            )
        })
    ]
}

/// Build messages for health check
pub fn health_prompt() -> Vec<Value> {
    vec![
        json!({
            "role": "system",
            "content": "You are a health check endpoint. Respond with ok: true."
        }),
        json!({
            "role": "user",
            "content": "Health check"
        })
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_narratives_prompt_includes_version() {
        let messages = narratives_prompt("test lens");
        let system_msg = messages[0]["content"].as_str().unwrap();
        assert!(system_msg.contains(NARRATIVES_PROMPT_VERSION));
    }

    #[test]
    fn test_stances_prompt_includes_version() {
        let messages = stances_prompt("test narrative", "test lens");
        let system_msg = messages[0]["content"].as_str().unwrap();
        assert!(system_msg.contains(STANCES_PROMPT_VERSION));
    }

    #[test]
    fn test_manifesto_prompt_includes_version() {
        let messages = manifesto_prompt(&[ManifestoInput {
            narrative_title: "Test".into(),
            narrative_text: "Test narrative".into(),
            stances: vec!["Stance 1".into()],
        }]);
        let system_msg = messages[0]["content"].as_str().unwrap();
        assert!(system_msg.contains(MANIFESTO_PROMPT_VERSION));
    }

    #[test]
    fn test_summary_prompt_includes_version() {
        let messages = summary_prompt(&SummaryInput {
            lens_text: "test".into(),
            narrative_text: "test".into(),
            stances: vec![],
            reflections: vec![],
        });
        let system_msg = messages[0]["content"].as_str().unwrap();
        assert!(system_msg.contains(SUMMARY_PROMPT_VERSION));
    }
}
