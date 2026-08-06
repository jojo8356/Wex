// Quality-lint function: parse_stderr_diagnostic.
pub fn parse_stderr_diagnostic(stderr: Vec<u8>) -> serde_json::Value {
    let stderr = String::from_utf8(stderr).expect("stderr utf8");
    let diagnostic_line = stderr
        .lines()
        .find(|line| line.starts_with('{'))
        .expect("diagnostic line");
    serde_json::from_str(diagnostic_line).expect("diagnostic json")
}
