/// Extract a fenced code block's content by its opening tag (e.g. "```json")
pub fn extract_json(response: &str, tag: &str) -> Option<String> {
    let end_tag = "```";

    if let Some(start_pos) = response.find(tag) {
        let search_area = &response[start_pos + tag.len()..];
        if let Some(end_pos) = search_area.find(end_tag) {
            return Some(search_area[..end_pos].trim().to_string());
        }
    }
    None
}

/// Strip markdown code fences from AI output
pub fn make_content_clean(content: &str) -> String {
    let mut clean_content = content.trim();
    if clean_content.starts_with("```json") {
        clean_content = clean_content.trim_start_matches("```json");
    } else if clean_content.starts_with("```") {
        clean_content = clean_content.trim_start_matches("```");
    }
    if clean_content.ends_with("```") {
        clean_content = clean_content.trim_end_matches("```");
    }
    clean_content.trim().to_string()
}
