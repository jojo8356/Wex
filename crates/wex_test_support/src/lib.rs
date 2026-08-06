//! Test helpers for Wex compiler stories.

// Quality-lint function: fixture_path.
pub fn fixture_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new("fixtures").join(name)
}
