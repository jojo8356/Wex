use serde_json::Value;

// Quality-lint function: require_string_at_path.
pub(super) fn require_string_at_path(
    value: &Value,
    artifact: &str,
    path: &[&str],
    expected: &str,
) -> Result<(), String> {
    let actual = string_at_path(value, artifact, path)?;
    if actual != expected {
        return Err(format!(
            "Wex verify failed: artifact `{artifact}` field `{}` is `{actual}`, expected `{expected}`.",
            path.join(".")
        ));
    }
    Ok(())
}

// Quality-lint function: require_bool_at_path.
pub(super) fn require_bool_at_path(
    value: &Value,
    artifact: &str,
    path: &[&str],
    expected: bool,
) -> Result<(), String> {
    let actual = bool_at_path(value, artifact, path)?;
    if actual != expected {
        return Err(format!(
            "Wex verify failed: artifact `{artifact}` field `{}` is `{actual}`, expected `{expected}`.",
            path.join(".")
        ));
    }
    Ok(())
}

// Quality-lint function: require_string_array_contains_all_at_path.
pub(super) fn require_string_array_contains_all_at_path(
    value: &Value,
    artifact: &str,
    path: &[&str],
    expected: &[&str],
) -> Result<(), String> {
    let array = array_at_path(value, artifact, path)?;
    let actual = array
        .iter()
        .map(|item| {
            item.as_str().ok_or_else(|| {
                format!(
                    "Wex verify failed: artifact `{artifact}` field `{}` must contain only strings.",
                    path.join(".")
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    for expected_value in expected {
        if !actual.contains(expected_value) {
            return Err(format!(
                "Wex verify failed: artifact `{artifact}` field `{}` is missing required value `{expected_value}`.",
                path.join(".")
            ));
        }
    }
    Ok(())
}

// Quality-lint function: string_at_path.
pub(super) fn string_at_path(
    value: &Value,
    artifact: &str,
    path: &[&str],
) -> Result<String, String> {
    value_at_path(value, artifact, path)?
        .as_str()
        .map(ToString::to_string)
        .ok_or_else(|| {
            format!(
                "Wex verify failed: artifact `{artifact}` field `{}` must be a JSON string.",
                path.join(".")
            )
        })
}

// Quality-lint function: bool_at_path.
pub(super) fn bool_at_path(value: &Value, artifact: &str, path: &[&str]) -> Result<bool, String> {
    value_at_path(value, artifact, path)?
        .as_bool()
        .ok_or_else(|| {
            format!(
                "Wex verify failed: artifact `{artifact}` field `{}` must be a JSON boolean.",
                path.join(".")
            )
        })
}

// Quality-lint function: u64_at_path.
pub(super) fn u64_at_path(value: &Value, artifact: &str, path: &[&str]) -> Result<u64, String> {
    value_at_path(value, artifact, path)?
        .as_u64()
        .ok_or_else(|| {
            format!(
                "Wex verify failed: artifact `{artifact}` field `{}` must be a JSON integer.",
                path.join(".")
            )
        })
}

// Quality-lint function: u32_at_path.
pub(super) fn u32_at_path(value: &Value, artifact: &str, path: &[&str]) -> Result<u32, String> {
    let actual = u64_at_path(value, artifact, path)?;
    u32::try_from(actual).map_err(|_| {
        format!(
            "Wex verify failed: artifact `{artifact}` field `{}` is too large for u32.",
            path.join(".")
        )
    })
}

// Quality-lint function: array_at_path.
pub(super) fn array_at_path<'a>(
    value: &'a Value,
    artifact: &str,
    path: &[&str],
) -> Result<&'a [Value], String> {
    value_at_path(value, artifact, path)?
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| {
            format!(
                "Wex verify failed: artifact `{artifact}` field `{}` must be a JSON array.",
                path.join(".")
            )
        })
}

// Quality-lint function: value_at_path.
pub(super) fn value_at_path<'a>(
    value: &'a Value,
    artifact: &str,
    path: &[&str],
) -> Result<&'a Value, String> {
    let mut current = value;
    for segment in path {
        current = current.get(*segment).ok_or_else(|| {
            format!(
                "Wex verify failed: artifact `{artifact}` is missing required field `{}`.",
                path.join(".")
            )
        })?;
    }
    Ok(current)
}

// Quality-lint function: optional_string_at_path.
pub(super) fn optional_string_at_path(
    value: &Value,
    artifact: &str,
    path: &[&str],
) -> Result<Option<String>, String> {
    let actual = value_at_path(value, artifact, path)?;
    if actual.is_null() {
        return Ok(None);
    }
    actual
        .as_str()
        .map(|value| Some(value.to_string()))
        .ok_or_else(|| {
            format!(
                "Wex verify failed: artifact `{artifact}` field `{}` must be a JSON string or null.",
                path.join(".")
            )
        })
}
