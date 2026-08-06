use std::{fs, path::PathBuf};

use crate::temp_dir_support::temp_dir;

// Quality-lint function: temp_source.
pub fn temp_source(prefix: &str, source: &str) -> PathBuf {
    let dir = temp_dir(prefix);
    let path = dir.join("input.wex");
    fs::write(&path, source).expect("temp source");
    path
}
