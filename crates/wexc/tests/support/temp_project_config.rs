use std::{fs, path::PathBuf};

use crate::temp_dir_support::temp_dir;

// Quality-lint function: temp_project_config.
pub fn temp_project_config(prefix: &str, config: &str) -> PathBuf {
    let dir = temp_dir(prefix);
    let path = dir.join("wex-project.json");
    fs::write(&path, config).expect("temp project config");
    path
}
