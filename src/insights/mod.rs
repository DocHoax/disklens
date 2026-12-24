pub mod engine;
pub mod models;
pub mod recommendations;

pub use engine::InsightsEngine;
#[allow(unused_imports)]
pub use models::{
    Confidence, Insight, InsightCategory, IntelligenceReport, Severity, StorageSummary,
};
