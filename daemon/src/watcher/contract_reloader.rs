use std::path::Path;

pub fn contracts_snapshot_path(project_root: &Path) -> std::path::PathBuf {
    project_root.join(".phasegate").join("contracts.json")
}
