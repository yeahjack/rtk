use crate::core::{config, line_cap, tee};
use std::borrow::Cow;

pub(super) fn cap<'a>(output: &'a str, raw: &str, command: &str, needle: &str) -> Cow<'a, str> {
    let max = config::limits().max_line_chars;
    let mut lines = raw.lines().enumerate();
    line_cap::cap_lines(
        output,
        max,
        || tee::force_tee_hint(output, command),
        |i, body| {
            let (_, line) = lines.find(|(index, _)| *index == i)?;
            let (_, _, is_match, content) = super::parse_match_line(line)?;
            if !is_match {
                return None;
            }
            let prefix = body.strip_suffix(content)?;
            window(prefix, content, needle, max)
        },
    )
}

fn window(prefix: &str, content: &str, needle: &str, max: usize) -> Option<String> {
    let hit = content.find(needle)?;
    let width = max.checked_sub(prefix.chars().count())?;
    let padding = width.checked_sub(needle.chars().count())?;
    let before = &content[..hit];
    let after = &content[hit + needle.len()..];
    let right = after.chars().take(padding.div_ceil(2)).count();
    let start = before
        .char_indices()
        .rev()
        .nth(padding - right)
        .map(|(i, ch)| i + ch.len_utf8())?;
    let visible = &content[start..];
    let end = visible
        .char_indices()
        .nth(width)
        .map_or(visible.len(), |(i, _)| i);
    Some(format!("{prefix}…{}", &visible[..end]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_match_keeps_prefix_and_utf8_boundaries() {
        assert_eq!(
            window("a:1:", "abcdefghijkl中你文XYZ", "你", 9).unwrap(),
            "a:1:…l中你文X"
        );
        assert_eq!(window("", "abcd😁fgHI", "HI", 4).unwrap(), "…fgHI");
        assert_eq!(window("", "abcdef", "ef", 2).unwrap(), "…ef");
    }
    #[test]
    fn fallback_for_missing_early_or_oversize_matches() {
        assert_eq!(window("", "word....", "word", 5), None);
        assert_eq!(window("", "abcdefgh", "xyz", 3), None);
        assert_eq!(window("a:", "abcdef", "def", 4), None);
        assert_eq!(window("long", "abcdef", "f", 2), None);
    }

    #[test]
    fn match_windows_follow_short_lines_and_skip_context() {
        let long = format!("{}XYZ", "α".repeat(3000));
        let output = format!("1:abc\n2-{long}\n3:{long}\n");
        let raw = format!("a\0{}:abc\na\0{}-{long}\na\0{}:{long}\n", 1, 2, 3);
        let preview = cap(&output, &raw, "grep", "XYZ");
        let mut lines = preview.lines();
        assert_eq!(lines.next(), Some("1:abc"));
        assert!(!lines.next().unwrap().contains("XYZ"));
        let hit = lines.next().unwrap();
        assert!(hit.starts_with("3:…"));
        assert!(hit.contains("XYZ"));
    }
}
