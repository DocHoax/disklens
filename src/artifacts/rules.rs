use crate::artifacts::ArtifactCategory;
use std::collections::HashMap;

pub struct ArtifactRule {
    pub name: String,
    pub category: ArtifactCategory,
    pub potentially_reclaimable: bool,
    pub caveats: Vec<String>,
}

pub struct RuleMatcher {
    rules: HashMap<String, ArtifactRule>,
}

impl RuleMatcher {
    pub fn new() -> Self {
        let mut rules = HashMap::new();
        let js_patterns = [
            "node_modules",
            ".next",
            ".nuxt",
            ".turbo",
            "coverage",
            "dist",
        ];
        for p in js_patterns {
            rules.insert(
                p.to_string(),
                ArtifactRule {
                    name: p.to_string(),
                    category: ArtifactCategory::JavaScript,
                    potentially_reclaimable: true,
                    caveats: vec![
                        "Can be regenerated via package manager install/build.".to_string(),
                    ],
                },
            );
        }

        let rust_patterns = ["target"];
        for p in rust_patterns {
            rules.insert(
                p.to_string(),
                ArtifactRule {
                    name: p.to_string(),
                    category: ArtifactCategory::Rust,
                    potentially_reclaimable: true,
                    caveats: vec!["Can be regenerated via cargo build.".to_string()],
                },
            );
        }

        let py_patterns = [
            ".venv",
            "venv",
            "__pycache__",
            ".pytest_cache",
            ".mypy_cache",
        ];
        for p in py_patterns {
            rules.insert(
                p.to_string(),
                ArtifactRule {
                    name: p.to_string(),
                    category: ArtifactCategory::Python,
                    potentially_reclaimable: true,
                    caveats: vec!["Virtual environment or cache can be recreated.".to_string()],
                },
            );
        }

        let java_patterns = [".gradle", "out"];
        for p in java_patterns {
            rules.insert(
                p.to_string(),
                ArtifactRule {
                    name: p.to_string(),
                    category: ArtifactCategory::Java,
                    potentially_reclaimable: true,
                    caveats: vec!["Compiled build outputs can be regenerated.".to_string()],
                },
            );
        }

        let gen_patterns = ["tmp", "temp", ".cache"];
        for p in gen_patterns {
            rules.insert(
                p.to_string(),
                ArtifactRule {
                    name: p.to_string(),
                    category: ArtifactCategory::General,
                    potentially_reclaimable: false,
                    caveats: vec!["General artifact or cache directory.".to_string()],
                },
            );
        }

        Self { rules }
    }

    pub fn match_rule(&self, name: &str) -> Option<&ArtifactRule> {
        self.rules.get(name)
    }
}

impl Default for RuleMatcher {
    fn default() -> Self {
        Self::new()
    }
}
