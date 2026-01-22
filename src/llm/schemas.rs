use serde_json::{json, Value};

/// JSON Schema for NarrativesResponse (Structured Outputs)
pub fn narratives_schema() -> Value {
    json!({
        "name": "narratives_response",
        "strict": true,
        "schema": {
            "type": "object",
            "properties": {
                "narratives": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "idx": { "type": "integer" },
                            "title": { "type": "string" },
                            "narrative": { "type": "string" },
                            "tone_tags": {
                                "type": "array",
                                "items": { "type": "string" }
                            },
                            "guardrails": {
                                "type": "array",
                                "items": { "type": "string" }
                            }
                        },
                        "required": ["idx", "title", "narrative", "tone_tags", "guardrails"],
                        "additionalProperties": false
                    }
                },
                "meta": {
                    "type": "object",
                    "properties": {
                        "prompt_version": { "type": "string" },
                        "language": { "type": "string" }
                    },
                    "required": ["prompt_version", "language"],
                    "additionalProperties": false
                }
            },
            "required": ["narratives", "meta"],
            "additionalProperties": false
        }
    })
}

/// JSON Schema for StancesResponse (Structured Outputs)
pub fn stances_schema() -> Value {
    json!({
        "name": "stances_response",
        "strict": true,
        "schema": {
            "type": "object",
            "properties": {
                "stances": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "idx": { "type": "integer" },
                            "text": { "type": "string" },
                            "riddle": { "type": ["string", "null"] }
                        },
                        "required": ["idx", "text", "riddle"],
                        "additionalProperties": false
                    }
                },
                "meta": {
                    "type": "object",
                    "properties": {
                        "prompt_version": { "type": "string" }
                    },
                    "required": ["prompt_version"],
                    "additionalProperties": false
                }
            },
            "required": ["stances", "meta"],
            "additionalProperties": false
        }
    })
}

/// JSON Schema for ManifestoResponse (Structured Outputs)
pub fn manifesto_schema() -> Value {
    json!({
        "name": "manifesto_response",
        "strict": true,
        "schema": {
            "type": "object",
            "properties": {
                "manifesto": {
                    "type": "object",
                    "properties": {
                        "title": { "type": "string" },
                        "text": { "type": "string" },
                        "lines": {
                            "type": "array",
                            "items": { "type": "string" }
                        }
                    },
                    "required": ["title", "text", "lines"],
                    "additionalProperties": false
                },
                "meta": {
                    "type": "object",
                    "properties": {
                        "prompt_version": { "type": "string" }
                    },
                    "required": ["prompt_version"],
                    "additionalProperties": false
                }
            },
            "required": ["manifesto", "meta"],
            "additionalProperties": false
        }
    })
}

/// JSON Schema for SummaryResponse (Structured Outputs)
pub fn summary_schema() -> Value {
    json!({
        "name": "summary_response",
        "strict": true,
        "schema": {
            "type": "object",
            "properties": {
                "summary": {
                    "type": "object",
                    "properties": {
                        "title": { "type": "string" },
                        "text": { "type": "string" },
                        "highlights": {
                            "type": "array",
                            "items": { "type": "string" }
                        },
                        "what_stuck": {
                            "type": "array",
                            "items": { "type": "string" }
                        },
                        "what_changed": {
                            "type": "array",
                            "items": { "type": "string" }
                        },
                        "next_lens_suggestions": {
                            "type": "array",
                            "items": { "type": "string" }
                        }
                    },
                    "required": ["title", "text", "highlights", "what_stuck", "what_changed", "next_lens_suggestions"],
                    "additionalProperties": false
                },
                "meta": {
                    "type": "object",
                    "properties": {
                        "prompt_version": { "type": "string" }
                    },
                    "required": ["prompt_version"],
                    "additionalProperties": false
                }
            },
            "required": ["summary", "meta"],
            "additionalProperties": false
        }
    })
}

/// JSON Schema for health check (Structured Outputs)
pub fn health_schema() -> Value {
    json!({
        "name": "health_response",
        "strict": true,
        "schema": {
            "type": "object",
            "properties": {
                "ok": { "type": "boolean" }
            },
            "required": ["ok"],
            "additionalProperties": false
        }
    })
}
