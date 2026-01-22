use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StanceOutput {
    pub idx: i32,
    pub text: String,
    pub riddle: Option<String>,
}

pub fn generate_narratives(raw_text: &str) -> Vec<String> {
    tracing::debug!(text_length = raw_text.len(), "Generating narrative options");
    
    let words: Vec<&str> = raw_text.split_whitespace().collect();
    let word_count = words.len();
    
    let base = if word_count <= 3 {
        raw_text.to_string()
    } else {
        words.iter().take(5).copied().collect::<Vec<_>>().join(" ")
    };

    vec![
        format!("Through the lens of {}", base.to_lowercase()),
        format!("Exploring {} daily", base.to_lowercase()),
        format!("Living with awareness of {}", base.to_lowercase()),
    ]
}

pub fn generate_stances(narrative: &str) -> Vec<StanceOutput> {
    tracing::debug!("Generating stances for narrative");
    
    let core = narrative
        .replace("Through the lens of ", "")
        .replace("Exploring ", "")
        .replace("Living with awareness of ", "")
        .replace(" daily", "");

    vec![
        StanceOutput {
            idx: 0,
            text: format!("I notice {}", core),
            riddle: Some(format!("What does {} reveal?", core)),
        },
        StanceOutput {
            idx: 1,
            text: format!("I test {}", core),
            riddle: Some(format!("How does {} show up?", core)),
        },
        StanceOutput {
            idx: 2,
            text: format!("I embody {}", core),
            riddle: Some(format!("When is {} true?", core)),
        },
    ]
}

pub fn generate_summary(narrative: &str, reflections: &[(bool, Option<String>)]) -> String {
    tracing::debug!(reflection_count = reflections.len(), "Generating summary");
    
    let tested_count = reflections.iter().filter(|(t, _)| *t).count();
    let total_count = reflections.len();
    
    let notes: Vec<String> = reflections
        .iter()
        .filter_map(|(_, n)| n.clone())
        .take(10)
        .collect();

    let mut summary = format!("# Through Summary\n\n## Lens\n{}\n\n", narrative);
    summary.push_str(&format!("## Journey\n- Total reflections: {}\n", total_count));
    summary.push_str(&format!("- Tested moments: {}\n\n", tested_count));
    
    if !notes.is_empty() {
        summary.push_str("## Key Notes\n");
        for note in notes {
            summary.push_str(&format!("- {}\n", note));
        }
    } else {
        summary.push_str("## Key Notes\n- (no notes recorded)\n");
    }

    summary
}

pub fn generate_manifesto(narrative: &str) -> String {
    format!(
        "You are on a journey through {}. Each day is an opportunity to notice, test, and embody this lens.",
        narrative.to_lowercase()
    )
}
