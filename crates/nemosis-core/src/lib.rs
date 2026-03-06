//! nemosis-core — Core engine for Knowledge Osmosis
//!
//! Provides the Distiller trait and supporting types for ingesting
//! OpenClaw execution traces and synthesizing SKILL.md files.

use serde::{Deserialize, Serialize};

/// A single execution trace entry from OpenClaw.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceEntry {
    pub timestamp: String,
    pub tool_name: String,
    pub input: serde_json::Value,
    pub output: serde_json::Value,
}

/// An execution log containing one or more trace entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionLog {
    pub session_id: String,
    pub model: String,
    pub entries: Vec<TraceEntry>,
}

/// The distilled output — a SKILL.md representation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistilledSkill {
    /// YAML frontmatter fields
    pub name: String,
    pub description: String,
    pub version: String,
    /// Markdown body with instructions
    pub body: String,
}

/// Core trait for the distillation pipeline.
///
/// Implementations ingest execution logs and produce SKILL.md content
/// by interfacing with a Teacher model.
pub trait Distiller {
    type Error: std::error::Error;

    /// Ingest raw JSON execution logs from OpenClaw.
    fn ingest(&mut self, log: ExecutionLog) -> Result<(), Self::Error>;

    /// Distill ingested logs into a SKILL.md.
    fn distill(&self) -> Result<DistilledSkill, Self::Error>;
}

/// Format a DistilledSkill as a complete SKILL.md string.
pub fn render_skill_md(skill: &DistilledSkill) -> String {
    format!(
        "---\nname: {}\ndescription: {}\nversion: {}\n---\n\n{}",
        skill.name, skill.description, skill.version, skill.body
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_skill_md() {
        let skill = DistilledSkill {
            name: "test-skill".to_string(),
            description: "A test skill".to_string(),
            version: "0.1.0".to_string(),
            body: "# Test\n\nThis is a test skill.".to_string(),
        };
        let rendered = render_skill_md(&skill);
        assert!(rendered.starts_with("---\n"));
        assert!(rendered.contains("name: test-skill"));
        assert!(rendered.contains("# Test"));
    }
}
