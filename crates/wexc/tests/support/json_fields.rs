// Quality-lint function: extract_u64_field.
pub fn extract_u64_field(json: &str, field: &str) -> u64 {
    let marker = format!(r#""{field}":"#);
    let start = json.find(&marker).expect("field") + marker.len();
    let digits = json[start..]
        .chars()
        .take_while(|char| char.is_ascii_digit())
        .collect::<String>();
    digits.parse().expect("u64 field")
}
