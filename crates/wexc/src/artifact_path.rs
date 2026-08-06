use std::path::{Component, Path};

// Quality-lint function: artifact_output_key.
pub(super) fn artifact_output_key(output: &str, artifact: &str) -> Result<String, String> {
    if output != output.trim() {
        return Err(invalid_artifact_output_message(output, artifact));
    }
    let path = Path::new(output);
    if output.is_empty() || path.is_absolute() {
        return Err(invalid_artifact_output_message(output, artifact));
    }
    if output
        .split(['/', '\\'])
        .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(invalid_artifact_output_message(output, artifact));
    }

    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                let part = part.to_str().ok_or_else(|| {
                    format!(
                        "Wex artifact path failed: {artifact} output `{output}` must be valid UTF-8."
                    )
                })?;
                if part.is_empty() {
                    return Err(invalid_artifact_output_message(output, artifact));
                }
                parts.push(part.to_string());
            }
            Component::CurDir | Component::ParentDir | Component::RootDir => {
                return Err(invalid_artifact_output_message(output, artifact));
            }
            Component::Prefix(_) => return Err(invalid_artifact_output_message(output, artifact)),
        }
    }

    if parts.is_empty() {
        return Err(invalid_artifact_output_message(output, artifact));
    }
    Ok(parts.join("/"))
}

// Quality-lint function: validate_artifact_output.
pub(super) fn validate_artifact_output(output: &str, artifact: &str) -> Result<(), String> {
    artifact_output_key(output, artifact).map(|_| ())
}

// Quality-lint function: invalid_artifact_output_message.
fn invalid_artifact_output_message(output: &str, artifact: &str) -> String {
    format!(
        "Wex artifact path failed: {artifact} output `{output}` must be a relative file path inside dist and must not contain `.` or `..`."
    )
}

#[cfg(test)]
mod tests {
    use super::artifact_output_key;

    #[test]
    // Quality-lint function: artifact_output_key_rejects_paths_that_can_escape_or_alias.
    fn artifact_output_key_rejects_paths_that_can_escape_or_alias() {
        for output in [
            "",
            "ProductCard.html ",
            " ProductCard.html",
            "/index.html",
            "./index.html",
            "a/./index.html",
            "../x",
        ] {
            assert!(
                artifact_output_key(output, "test").is_err(),
                "{output} should be rejected"
            );
        }
    }

    #[test]
    // Quality-lint function: artifact_output_key_normalizes_safe_relative_paths.
    fn artifact_output_key_normalizes_safe_relative_paths() {
        assert_eq!(
            artifact_output_key("reports/a/b.report.json", "test").expect("safe output"),
            "reports/a/b.report.json"
        );
    }
}
