use std::{
    fs,
    path::{Path, PathBuf},
};

// Quality-lint const: MAX_MAGIC_NUMBER_DEBT.
const MAX_MAGIC_NUMBER_DEBT: usize = 45;
// Quality-lint const: MAX_PUBLIC_DOC_MISSING_DEBT.
const MAX_PUBLIC_DOC_MISSING_DEBT: usize = 106;
// Quality-lint const: MAX_RUST_ITEM_COMMENT_DEBT.
const MAX_RUST_ITEM_COMMENT_DEBT: usize = 16;
// Quality-lint const: MAX_GENERATED_JS_TERNARY_DEBT.
const MAX_GENERATED_JS_TERNARY_DEBT: usize = 0;
// Quality-lint const: MAX_STRICT_COMMENT_VIOLATIONS_REPORTED.
const MAX_STRICT_COMMENT_VIOLATIONS_REPORTED: usize = 50;

// Quality-lint const: ALLOWED_NUMBER_LITERALS.
const ALLOWED_NUMBER_LITERALS: &[&str] = &[
    "-1", "0", "1", "2", "3", "4", "8", "10", "16", "32", "50", "64", "100", "127", "128", "200",
    "255", "256", "404", "4096", "4173", "65536",
];

#[derive(Default)]
// Quality-lint struct: QualityMetrics.
struct QualityMetrics {
    checked_files: usize,
    maintained_js_ternaries: usize,
    generated_js_ternary_debt: usize,
    magic_number_debt: usize,
    missing_public_doc_debt: usize,
    missing_rust_item_comment_debt: usize,
    reported_rust_item_comment_violations: usize,
    malformed_work_comments: usize,
}

// Quality-lint struct: QualityViolation.
struct QualityViolation {
    path: PathBuf,
    line: usize,
    message: String,
}

// User-facing knobs for the Rust project quality linter.
// Quality-lint struct: QualityLintConfig.
struct QualityLintConfig {
    root: PathBuf,
    rust_comments: RustCommentMode,
}

// Controls how aggressively Rust item comments are enforced.
#[derive(Clone, Copy, Eq, PartialEq)]
// Quality-lint enum: RustCommentMode.
enum RustCommentMode {
    Off,
    Ratchet,
    Strict,
}

// Provides stable text labels for CLI output.
// Quality-lint impl block.
impl RustCommentMode {
    // Stable CLI spelling for reports and documentation.
    // Quality-lint function: as_str.
    fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Ratchet => "ratchet",
            Self::Strict => "strict",
        }
    }
}

// Quality-lint function: run_quality_lint.
pub(super) fn run_quality_lint(args: &[String]) -> Result<(), String> {
    let config = parse_quality_lint_args(args)?;
    let files = collect_checked_files(&config.root)?;
    let mut metrics = QualityMetrics::default();
    let mut violations = Vec::new();

    for file in files {
        metrics.checked_files += 1;
        let source = fs::read_to_string(&file).map_err(|err| {
            format!(
                "Wex quality lint failed: cannot read `{}`: {err}",
                file.display()
            )
        })?;
        lint_work_comment_format(&file, &source, &mut metrics, &mut violations);
        lint_ternaries(&file, &source, &mut metrics, &mut violations);
        if file.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            metrics.magic_number_debt += count_magic_numbers(&source);
            metrics.missing_public_doc_debt += count_missing_public_docs(&source);
            if config.rust_comments != RustCommentMode::Off {
                lint_rust_item_comments(
                    &file,
                    &source,
                    config.rust_comments,
                    &mut metrics,
                    &mut violations,
                );
            }
        }
    }

    push_debt_regression(
        &mut violations,
        &config.root,
        "magic-number debt",
        metrics.magic_number_debt,
        MAX_MAGIC_NUMBER_DEBT,
    );
    push_debt_regression(
        &mut violations,
        &config.root,
        "missing public Rust documentation debt",
        metrics.missing_public_doc_debt,
        MAX_PUBLIC_DOC_MISSING_DEBT,
    );
    match config.rust_comments {
        RustCommentMode::Off => {}
        RustCommentMode::Ratchet => push_debt_regression(
            &mut violations,
            &config.root,
            "missing Rust item comment debt",
            metrics.missing_rust_item_comment_debt,
            MAX_RUST_ITEM_COMMENT_DEBT,
        ),
        RustCommentMode::Strict => push_debt_regression(
            &mut violations,
            &config.root,
            "missing Rust item comment",
            metrics.missing_rust_item_comment_debt,
            0,
        ),
    }
    push_debt_regression(
        &mut violations,
        &config.root,
        "generated JavaScript ternary debt",
        metrics.generated_js_ternary_debt,
        MAX_GENERATED_JS_TERNARY_DEBT,
    );

    println!(
        "Wex quality lint checked {} files: rust_comments_mode={}, js_ternaries={}, generated_js_ternary_debt={}, magic_number_debt={}, missing_public_doc_debt={}, missing_rust_item_comment_debt={}, malformed_work_comments={}",
        metrics.checked_files,
        config.rust_comments.as_str(),
        metrics.maintained_js_ternaries,
        metrics.generated_js_ternary_debt,
        metrics.magic_number_debt,
        metrics.missing_public_doc_debt,
        metrics.missing_rust_item_comment_debt,
        metrics.malformed_work_comments
    );

    if violations.is_empty() {
        return Ok(());
    }

    for violation in &violations {
        eprintln!(
            "{}:{}: {}",
            violation.path.display(),
            violation.line,
            violation.message
        );
    }
    Err(format!(
        "Wex quality lint failed with {} violation(s).",
        violations.len()
    ))
}

// Quality-lint function: parse_quality_lint_args.
fn parse_quality_lint_args(args: &[String]) -> Result<QualityLintConfig, String> {
    let usage =
        "Usage: wexc quality-lint [--root <project-root>] [--rust-comments <off|ratchet|strict>]";
    let mut root = PathBuf::from(".");
    let mut rust_comments = RustCommentMode::Ratchet;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--root" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                root = PathBuf::from(value);
                index += 2;
            }
            "--rust-comments" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                rust_comments = parse_rust_comment_mode(value)?;
                index += 2;
            }
            _ => return Err(usage.to_string()),
        }
    }
    Ok(QualityLintConfig {
        root,
        rust_comments,
    })
}

// Converts the CLI comment mode into the internal enforcement strategy.
// Quality-lint function: parse_rust_comment_mode.
fn parse_rust_comment_mode(value: &str) -> Result<RustCommentMode, String> {
    match value {
        "off" => Ok(RustCommentMode::Off),
        "ratchet" => Ok(RustCommentMode::Ratchet),
        "strict" => Ok(RustCommentMode::Strict),
        _ => Err("Usage: wexc quality-lint [--root <project-root>] [--rust-comments <off|ratchet|strict>]".to_string()),
    }
}

// Quality-lint function: collect_checked_files.
fn collect_checked_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    if root.join("src").exists() {
        collect_checked_files_from_dir(&root.join("src"), &mut files)?;
    }
    if root.join("tests").exists() {
        collect_checked_files_from_dir(&root.join("tests"), &mut files)?;
    }
    for checked_root in ["crates", "examples", "fixtures"] {
        let path = root.join(checked_root);
        if path.exists() {
            collect_checked_files_from_dir(&path, &mut files)?;
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

// Quality-lint function: collect_checked_files_from_dir.
fn collect_checked_files_from_dir(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries = fs::read_dir(dir)
        .map_err(|err| {
            format!(
                "Wex quality lint failed: cannot list `{}`: {err}",
                dir.display()
            )
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| {
            format!(
                "Wex quality lint failed: cannot list `{}`: {err}",
                dir.display()
            )
        })?;
    entries.sort_by_key(|entry| entry.path());

    for entry in entries {
        let path = entry.path();
        let file_type = entry.file_type().map_err(|err| {
            format!(
                "Wex quality lint failed: cannot inspect `{}`: {err}",
                path.display()
            )
        })?;
        if file_type.is_dir() {
            if !is_skipped_dir(&path) {
                collect_checked_files_from_dir(&path, files)?;
            }
        } else if file_type.is_file() && is_checked_extension(&path) {
            files.push(path);
        }
    }
    Ok(())
}

// Quality-lint function: is_skipped_dir.
fn is_skipped_dir(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| matches!(name, "target" | "dist" | "node_modules" | ".git"))
}

// Quality-lint function: is_checked_extension.
fn is_checked_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            matches!(
                ext,
                "rs" | "wex" | "js" | "jsx" | "ts" | "tsx" | "html" | "css"
            )
        })
}

// Quality-lint function: lint_work_comment_format.
fn lint_work_comment_format(
    path: &Path,
    source: &str,
    metrics: &mut QualityMetrics,
    violations: &mut Vec<QualityViolation>,
) {
    for (line_index, line) in source.lines().enumerate() {
        let Some(tag) = work_comment_tag(line) else {
            continue;
        };
        let expected = format!("{tag}(WEX-");
        if line.contains(&expected) {
            continue;
        }
        metrics.malformed_work_comments += 1;
        violations.push(QualityViolation {
            path: path.to_path_buf(),
            line: line_index + 1,
            message: format!("work comment tag `{tag}` must include a WEX issue id and a reason"),
        });
    }
}

// Quality-lint function: work_comment_tag.
fn work_comment_tag(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_start();
    if !(trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*')) {
        return None;
    }
    ["TODO", "FIXME", "HACK", "XXX"]
        .into_iter()
        .find(|tag| line.contains(tag))
}

// Quality-lint function: lint_ternaries.
fn lint_ternaries(
    path: &Path,
    source: &str,
    metrics: &mut QualityMetrics,
    violations: &mut Vec<QualityViolation>,
) {
    let extension = path.extension().and_then(|ext| ext.to_str());
    let maintained_js_file = matches!(extension, Some("js" | "jsx" | "ts" | "tsx" | "html"));
    for (line_index, line) in source.lines().enumerate() {
        if !looks_like_js_ternary(line) {
            continue;
        }
        if maintained_js_file {
            metrics.maintained_js_ternaries += 1;
            violations.push(QualityViolation {
                path: path.to_path_buf(),
                line: line_index + 1,
                message: "ternary condition is forbidden; use an explicit if/else branch"
                    .to_string(),
            });
        } else if extension == Some("rs") && looks_like_generated_js_line(line) {
            metrics.generated_js_ternary_debt += 1;
        }
    }
}

// Quality-lint function: looks_like_js_ternary.
fn looks_like_js_ternary(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.starts_with("//") || trimmed.starts_with("///") {
        return false;
    }
    trimmed.find('?').is_some_and(|question| {
        trimmed[question + 1..].contains(':')
            && !trimmed[..question].ends_with("http")
            && !trimmed[..question].ends_with("https")
    })
}

// Quality-lint function: looks_like_generated_js_line.
fn looks_like_generated_js_line(line: &str) -> bool {
    [
        "const ",
        "let ",
        "document.",
        "window.",
        "globalThis.",
        "querySelector",
        "=>",
        "Promise",
        "WebAssembly",
    ]
    .into_iter()
    .any(|marker| line.contains(marker))
}

// Quality-lint function: count_magic_numbers.
fn count_magic_numbers(source: &str) -> usize {
    let source_without_strings = strip_rust_strings_preserving_lines(source);
    source_without_strings
        .lines()
        .filter(|line| !is_magic_number_exempt_line(line))
        .map(count_magic_numbers_in_line)
        .sum()
}

// Quality-lint function: is_magic_number_exempt_line.
fn is_magic_number_exempt_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.is_empty()
        || trimmed.starts_with("//")
        || trimmed.starts_with("///")
        || trimmed.starts_with("#[")
        || trimmed.starts_with("const ")
        || trimmed.starts_with("pub const ")
        || trimmed.starts_with("static ")
        || trimmed.starts_with("pub static ")
        || trimmed.contains("DiagnosticCode::")
        || trimmed.contains("WEX")
}

// Quality-lint function: count_magic_numbers_in_line.
fn count_magic_numbers_in_line(line: &str) -> usize {
    let bytes = line.as_bytes();
    let mut count = 0;
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_digit()
            && previous_char_allows_number(bytes, index)
            && next_number_end(bytes, index).is_some()
        {
            let end = next_number_end(bytes, index).expect("checked above");
            let literal = &line[index..end];
            if !ALLOWED_NUMBER_LITERALS.contains(&literal) {
                count += 1;
            }
            index = end;
        } else {
            index += 1;
        }
    }
    count
}

// Quality-lint function: previous_char_allows_number.
fn previous_char_allows_number(bytes: &[u8], index: usize) -> bool {
    index == 0 || !is_identifier_byte(bytes[index - 1])
}

// Quality-lint function: next_number_end.
fn next_number_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut end = start;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end < bytes.len() && is_identifier_byte(bytes[end]) {
        return None;
    }
    Some(end)
}

// Quality-lint function: is_identifier_byte.
fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

// Quality-lint function: count_missing_public_docs.
fn count_missing_public_docs(source: &str) -> usize {
    let source_without_strings = strip_rust_strings_preserving_lines(source);
    let lines = source_without_strings.lines().collect::<Vec<_>>();
    lines
        .iter()
        .enumerate()
        .filter(|(index, line)| {
            starts_public_item(line) && !has_preceding_doc_comment(&lines, *index)
        })
        .count()
}

// Counts missing Rust item comments for focused parser tests.
#[cfg(test)]
// Quality-lint function: count_missing_rust_item_comments.
fn count_missing_rust_item_comments(source: &str) -> usize {
    let source_without_strings = strip_rust_strings_preserving_lines(source);
    let lines = source_without_strings.lines().collect::<Vec<_>>();
    lines
        .iter()
        .enumerate()
        .filter(|(index, line)| {
            starts_documentable_rust_item(line) && !has_preceding_item_comment(&lines, *index)
        })
        .count()
}

// Enforces or counts comments on Rust items, depending on the selected mode.
// Quality-lint function: lint_rust_item_comments.
fn lint_rust_item_comments(
    path: &Path,
    source: &str,
    mode: RustCommentMode,
    metrics: &mut QualityMetrics,
    violations: &mut Vec<QualityViolation>,
) {
    let source_without_strings = strip_rust_strings_preserving_lines(source);
    let lines = source_without_strings.lines().collect::<Vec<_>>();
    for (line_index, line) in lines.iter().enumerate() {
        if !starts_documentable_rust_item(line) || has_preceding_item_comment(&lines, line_index) {
            continue;
        }
        metrics.missing_rust_item_comment_debt += 1;
        if mode != RustCommentMode::Strict {
            continue;
        }
        if metrics.reported_rust_item_comment_violations >= MAX_STRICT_COMMENT_VIOLATIONS_REPORTED {
            continue;
        }
        metrics.reported_rust_item_comment_violations += 1;
        violations.push(QualityViolation {
            path: path.to_path_buf(),
            line: line_index + 1,
            message: "missing Rust item comment in strict mode".to_string(),
        });
    }
}

// Blanks Rust string literal contents while preserving byte layout and line numbers.
// Quality-lint function: strip_rust_strings_preserving_lines.
fn strip_rust_strings_preserving_lines(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut output = source.as_bytes().to_vec();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'"' {
            index = blank_quoted_string(bytes, &mut output, index);
            continue;
        }
        if let Some((prefix_start, content_start, hashes)) = raw_string_start(bytes, index) {
            let terminator = raw_string_terminator(hashes);
            let mut end = content_start;
            while end + terminator.len() <= bytes.len()
                && &bytes[end..end + terminator.len()] != terminator.as_slice()
            {
                end += 1;
            }
            let literal_end = (end + terminator.len()).min(bytes.len());
            blank_range_preserving_newlines(bytes, &mut output, prefix_start, literal_end);
            index = literal_end;
            continue;
        }
        index += 1;
    }
    String::from_utf8(output).expect("source was valid utf-8")
}

// Blanks a normal quoted string, handling escaped characters.
// Quality-lint function: blank_quoted_string.
fn blank_quoted_string(bytes: &[u8], output: &mut [u8], start: usize) -> usize {
    let mut index = start + 1;
    while index < bytes.len() {
        if bytes[index] == b'\\' {
            index = (index + 2).min(bytes.len());
            continue;
        }
        if bytes[index] == b'"' {
            let end = index + 1;
            blank_range_preserving_newlines(bytes, output, start, end);
            return end;
        }
        index += 1;
    }
    blank_range_preserving_newlines(bytes, output, start, bytes.len());
    bytes.len()
}

// Detects a raw string literal prefix at the current byte index.
// Quality-lint function: raw_string_start.
fn raw_string_start(bytes: &[u8], index: usize) -> Option<(usize, usize, usize)> {
    let mut cursor = index;
    if bytes.get(cursor) == Some(&b'b') {
        cursor += 1;
    }
    if bytes.get(cursor) != Some(&b'r') {
        return None;
    }
    cursor += 1;
    let hash_start = cursor;
    while bytes.get(cursor) == Some(&b'#') {
        cursor += 1;
    }
    if bytes.get(cursor) != Some(&b'"') {
        return None;
    }
    Some((index, cursor + 1, cursor - hash_start))
}

// Builds the raw string terminator for a hash count.
// Quality-lint function: raw_string_terminator.
fn raw_string_terminator(hashes: usize) -> Vec<u8> {
    let mut terminator = Vec::with_capacity(hashes + 1);
    terminator.push(b'"');
    terminator.extend(std::iter::repeat_n(b'#', hashes));
    terminator
}

// Replaces non-newline bytes in a range with spaces.
// Quality-lint function: blank_range_preserving_newlines.
fn blank_range_preserving_newlines(bytes: &[u8], output: &mut [u8], start: usize, end: usize) {
    for index in start..end {
        if bytes[index] != b'\n' {
            output[index] = b' ';
        }
    }
}

// Quality-lint function: starts_public_item.
fn starts_public_item(line: &str) -> bool {
    let trimmed = line.trim_start();
    [
        "pub fn ",
        "pub struct ",
        "pub enum ",
        "pub trait ",
        "pub type ",
        "pub const ",
        "pub static ",
        "pub mod ",
        "pub(crate) fn ",
        "pub(crate) struct ",
        "pub(crate) enum ",
        "pub(crate) trait ",
        "pub(super) fn ",
        "pub(super) struct ",
        "pub(super) enum ",
        "pub(super) trait ",
    ]
    .into_iter()
    .any(|prefix| trimmed.starts_with(prefix))
}

// Quality-lint function: starts_documentable_rust_item.
fn starts_documentable_rust_item(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("impl ") || trimmed.starts_with("impl<") {
        return true;
    }
    [
        "fn ",
        "struct ",
        "enum ",
        "trait ",
        "type ",
        "const ",
        "static ",
        "pub fn ",
        "pub struct ",
        "pub enum ",
        "pub trait ",
        "pub type ",
        "pub const ",
        "pub static ",
        "pub mod ",
        "pub(crate) fn ",
        "pub(crate) struct ",
        "pub(crate) enum ",
        "pub(crate) trait ",
        "pub(crate) type ",
        "pub(crate) const ",
        "pub(crate) static ",
        "pub(super) fn ",
        "pub(super) struct ",
        "pub(super) enum ",
        "pub(super) trait ",
        "pub(super) type ",
        "pub(super) const ",
        "pub(super) static ",
    ]
    .into_iter()
    .any(|prefix| trimmed.starts_with(prefix))
}

// Quality-lint function: has_preceding_doc_comment.
fn has_preceding_doc_comment(lines: &[&str], item_index: usize) -> bool {
    let mut index = item_index;
    while index > 0 {
        index -= 1;
        let trimmed = lines[index].trim_start();
        if trimmed.starts_with("#[") || trimmed.starts_with("#!") {
            continue;
        }
        return trimmed.starts_with("///") || trimmed.starts_with("//!");
    }
    false
}

// Quality-lint function: has_preceding_item_comment.
fn has_preceding_item_comment(lines: &[&str], item_index: usize) -> bool {
    let mut index = item_index;
    while index > 0 {
        index -= 1;
        let trimmed = lines[index].trim_start();
        if trimmed.starts_with("#[") || trimmed.starts_with("#!") {
            continue;
        }
        if trimmed.is_empty() {
            return false;
        }
        return trimmed.starts_with("///")
            || trimmed.starts_with("//!")
            || trimmed.starts_with("//")
            || trimmed.starts_with("/*")
            || trimmed.starts_with('*');
    }
    false
}

// Quality-lint function: push_debt_regression.
fn push_debt_regression(
    violations: &mut Vec<QualityViolation>,
    root: &Path,
    label: &str,
    actual: usize,
    maximum: usize,
) {
    if actual <= maximum {
        return;
    }
    violations.push(QualityViolation {
        path: root.to_path_buf(),
        line: 1,
        message: format!("{label} increased to {actual}; current ratchet maximum is {maximum}"),
    });
}

#[cfg(test)]
mod tests {
    use super::{
        count_magic_numbers, count_missing_public_docs, count_missing_rust_item_comments,
        looks_like_js_ternary, parse_quality_lint_args, work_comment_tag, RustCommentMode,
    };

    #[test]
    // Quality-lint function: detects_js_ternary_without_matching_rust_question_operator_noise.
    fn detects_js_ternary_without_matching_rust_question_operator_noise() {
        assert!(looks_like_js_ternary("value = ready ? a : b;"));
        assert!(!looks_like_js_ternary("let value = parse()?;"));
    }

    #[test]
    // Quality-lint function: counts_unexplained_magic_numbers.
    fn counts_unexplained_magic_numbers() {
        assert_eq!(
            count_magic_numbers("let timeout_ms = 750;\nconst OK: u32 = 750;"),
            1
        );
    }

    #[test]
    // Quality-lint function: counts_missing_docs_for_public_items.
    fn counts_missing_docs_for_public_items() {
        let source = "pub fn undocumented() {}\n/// Good.\npub struct Documented;\n";
        assert_eq!(count_missing_public_docs(source), 1);
    }

    #[test]
    // Quality-lint function: counts_missing_comments_for_public_and_private_items.
    fn counts_missing_comments_for_public_and_private_items() {
        let source = "fn undocumented() {}\n// Good.\nstruct Documented;\n";
        assert_eq!(count_missing_rust_item_comments(source), 1);
    }

    // Verifies that explicit strict mode is accepted by the CLI parser.
    #[test]
    // Quality-lint function: parses_rust_comment_mode_flag.
    fn parses_rust_comment_mode_flag() {
        let args = ["--rust-comments".to_string(), "strict".to_string()];
        let config = parse_quality_lint_args(&args).expect("strict mode should parse");
        assert!(matches!(config.rust_comments, RustCommentMode::Strict));
    }

    // Locks the default to the non-regressing comment ratchet.
    #[test]
    // Quality-lint function: defaults_rust_comment_mode_to_ratchet.
    fn defaults_rust_comment_mode_to_ratchet() {
        let config = parse_quality_lint_args(&[]).expect("empty args should parse");
        assert!(matches!(config.rust_comments, RustCommentMode::Ratchet));
    }

    #[test]
    // Quality-lint function: finds_work_comment_tags.
    fn finds_work_comment_tags() {
        assert_eq!(work_comment_tag("// TODO(WEX-1): tighten"), Some("TODO"));
    }
}
