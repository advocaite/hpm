use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DependencySource {
    #[serde(rename = "path")]
    Path { path: PathBuf },
    #[serde(rename = "registry")]
    Registry { url: Option<String> },
}
