use std::{
    fs,
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

use super::artifact_path::validate_artifact_output;

#[derive(Debug)]
// Quality-lint struct: StagedFile.
pub(super) struct StagedFile {
    /// Final relative path used when publishing the staged file.
    pub(super) relative_path: String,
    /// Temporary file path inside the staging directory.
    pub(super) staged_path: PathBuf,
}

#[derive(Debug)]
// Quality-lint struct: CommittedFile.
struct CommittedFile {
    final_path: PathBuf,
    backup_path: Option<PathBuf>,
}

// Quality-lint function: create_nested_staging_dir.
pub(super) fn create_nested_staging_dir(root: &Path, name: &str) -> Result<PathBuf, String> {
    let staging_dir = root.join(name).join(unique_suffix()?);
    fs::create_dir_all(&staging_dir).map_err(|err| {
        format!(
            "Cannot create staging directory `{}`: {err}",
            staging_dir.display()
        )
    })?;
    Ok(staging_dir)
}

// Quality-lint function: create_sibling_staging_dir.
pub(super) fn create_sibling_staging_dir(target: &Path, prefix: &str) -> Result<PathBuf, String> {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|err| {
        format!(
            "Cannot create output parent directory `{}`: {err}",
            parent.display()
        )
    })?;

    let staging_dir = parent.join(format!("{prefix}-{}", unique_suffix()?));
    fs::create_dir_all(&staging_dir).map_err(|err| {
        format!(
            "Cannot create staging directory `{}`: {err}",
            staging_dir.display()
        )
    })?;
    Ok(staging_dir)
}

// Quality-lint function: cleanup_staging_dir.
pub(super) fn cleanup_staging_dir(staging_dir: &Path) {
    let _ = fs::remove_dir_all(staging_dir);
}

// Quality-lint function: cleanup_nested_staging_dir.
pub(super) fn cleanup_nested_staging_dir(staging_dir: &Path) {
    cleanup_staging_dir(staging_dir);
    if let Some(parent) = staging_dir.parent() {
        let _ = fs::remove_dir(parent);
    }
}

// Quality-lint function: stage_text_file.
pub(super) fn stage_text_file(
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    relative_path: &str,
    contents: String,
    label: &str,
) -> Result<(), String> {
    validate_artifact_output(relative_path, label)?;
    let path = staging_dir.join(relative_path);
    create_parent_dir(&path, || {
        format!("Cannot create staged {label} output directory")
    })?;
    fs::write(&path, contents).map_err(|err| format!("Cannot stage {label} output: {err}"))?;
    staged.push(StagedFile {
        relative_path: relative_path.to_string(),
        staged_path: path,
    });
    Ok(())
}

// Quality-lint function: stage_binary_file.
/// Stages a binary artifact for later atomic publication.
pub(super) fn stage_binary_file(
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    relative_path: &str,
    contents: &[u8],
    label: &str,
) -> Result<(), String> {
    validate_artifact_output(relative_path, label)?;
    let path = staging_dir.join(relative_path);
    create_parent_dir(&path, || {
        format!("Cannot create staged {label} output directory")
    })?;
    fs::write(&path, contents).map_err(|err| format!("Cannot stage {label} output: {err}"))?;
    staged.push(StagedFile {
        relative_path: relative_path.to_string(),
        staged_path: path,
    });
    Ok(())
}

// Quality-lint function: stage_file_copy.
pub(super) fn stage_file_copy(
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    relative_path: &str,
    source: &Path,
    label: &str,
) -> Result<(), String> {
    validate_artifact_output(relative_path, label)?;
    let path = staging_dir.join(relative_path);
    create_parent_dir(&path, || {
        format!("Cannot create staged {label} output directory")
    })?;
    fs::copy(source, &path).map_err(|err| format!("Cannot stage {label} output: {err}"))?;
    staged.push(StagedFile {
        relative_path: relative_path.to_string(),
        staged_path: path,
    });
    Ok(())
}

// Quality-lint function: publish_staged_files.
pub(super) fn publish_staged_files(
    out_dir: &Path,
    staging_dir: &Path,
    staged: Vec<StagedFile>,
    label: &str,
) -> Result<(), String> {
    let backup_root = staging_dir.join(".backup");
    let mut committed = Vec::new();
    for file in staged {
        let final_path = out_dir.join(&file.relative_path);
        if let Some(parent) = final_path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                rollback_committed_files(&committed);
                return Err(format!("Cannot create {label} output directory: {err}"));
            }
        }

        let backup_path = if final_path.exists() {
            let backup_path = backup_root.join(&file.relative_path);
            if let Some(parent) = backup_path.parent() {
                if let Err(err) = fs::create_dir_all(parent) {
                    rollback_committed_files(&committed);
                    return Err(format!("Cannot create {label} backup directory: {err}"));
                }
            }
            if let Err(err) = fs::rename(&final_path, &backup_path) {
                rollback_committed_files(&committed);
                return Err(format!(
                    "Cannot backup existing {label} output `{}` before commit: {err}",
                    final_path.display()
                ));
            }
            Some(backup_path)
        } else {
            None
        };

        if let Err(err) = fs::rename(&file.staged_path, &final_path) {
            rollback_committed_files(&committed);
            if let Some(backup_path) = &backup_path {
                let _ = fs::rename(backup_path, &final_path);
            }
            return Err(format!(
                "Cannot commit staged {label} output `{}`: {err}",
                final_path.display()
            ));
        }
        committed.push(CommittedFile {
            final_path,
            backup_path,
        });
    }
    Ok(())
}

// Quality-lint function: publish_staged_directory.
pub(super) fn publish_staged_directory(
    staging_dir: &Path,
    target_dir: &Path,
    backup_prefix: &str,
    label: &str,
) -> Result<(), String> {
    let backup_dir = target_dir.with_file_name(format!("{backup_prefix}-{}", process::id()));
    if backup_dir.exists() {
        fs::remove_dir_all(&backup_dir).map_err(|err| {
            format!(
                "Cannot remove stale {label} backup directory `{}`: {err}",
                backup_dir.display()
            )
        })?;
    }

    let had_existing_target = target_dir.exists();
    if had_existing_target {
        fs::rename(target_dir, &backup_dir).map_err(|err| {
            format!(
                "Cannot backup existing {label} output directory `{}`: {err}",
                target_dir.display()
            )
        })?;
    }

    if let Err(err) = fs::rename(staging_dir, target_dir) {
        if had_existing_target {
            let _ = fs::rename(&backup_dir, target_dir);
        }
        return Err(format!(
            "Cannot commit staged {label} directory `{}` to `{}`: {err}",
            staging_dir.display(),
            target_dir.display()
        ));
    }

    if had_existing_target {
        let _ = fs::remove_dir_all(&backup_dir);
    }
    Ok(())
}

// Quality-lint function: unique_suffix.
fn unique_suffix() -> Result<String, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|err| format!("Cannot generate staging timestamp: {err}"))?
        .as_nanos();
    Ok(format!("{}-{nanos}", process::id()))
}

// Quality-lint function: create_parent_dir.
fn create_parent_dir(path: &Path, context: impl FnOnce() -> String) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", context()))?;
    }
    Ok(())
}

// Quality-lint function: rollback_committed_files.
fn rollback_committed_files(committed: &[CommittedFile]) {
    for file in committed.iter().rev() {
        let _ = fs::remove_file(&file.final_path);
        if let Some(backup_path) = &file.backup_path {
            let _ = fs::rename(backup_path, &file.final_path);
        }
    }
}
