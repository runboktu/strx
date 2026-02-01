use crate::error::{Error, Result};
use regex::Regex;

pub fn extract(input: &str, pattern: &str, group: usize, all: bool) -> Result<String> {
    let regex = Regex::new(pattern)?;

    if all {
        let mut results = Vec::new();
        for caps in regex.captures_iter(input) {
            if let Some(matched) = caps.get(group) {
                results.push(matched.as_str().to_string());
            }
        }
        Ok(results.join("\n"))
    } else {
        if let Some(caps) = regex.captures(input) {
            if let Some(matched) = caps.get(group) {
                return Ok(matched.as_str().to_string());
            }
        }
        Err(Error::Regex(format!("No match found for group {}", group)))
    }
}

pub fn replace(input: &str, from: &str, to: &str, use_regex: bool) -> Result<String> {
    if use_regex {
        let regex = Regex::new(from)?;
        Ok(regex.replace_all(input, to).to_string())
    } else {
        Ok(input.replace(from, to))
    }
}

pub fn sed(input: &str, expr: &str) -> Result<String> {
    let expr = expr.trim_start_matches("s");

    let delimiter = expr
        .chars()
        .next()
        .ok_or_else(|| Error::Regex("Missing delimiter".into()))?;

    let mut parts = expr.splitn(4, delimiter);

    parts.next(); // Skip the empty string before the first delimiter
    let pattern = parts
        .next()
        .ok_or_else(|| Error::Regex("Missing pattern".into()))?;
    let replacement = parts
        .next()
        .ok_or_else(|| Error::Regex("Missing replacement".into()))?;
    let flags = parts.next().unwrap_or("");

    let regex = Regex::new(pattern)?;

    if flags.contains('g') {
        Ok(regex.replace_all(input, replacement).to_string())
    } else {
        Ok(regex.replace(input, replacement).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_simple() {
        let result = extract("hello world 123", r"\d+", 0, false).unwrap();
        assert_eq!(result, "123");
    }

    #[test]
    fn test_extract_group() {
        let result = extract("hello 123 world 456", r"(\d+)", 1, false).unwrap();
        assert_eq!(result, "123");
    }

    #[test]
    fn test_extract_all() {
        let result = extract("hello 123 world 456", r"\d+", 0, true).unwrap();
        assert_eq!(result, "123\n456");
    }

    #[test]
    fn test_replace_simple() {
        let result = replace("hello world", "world", "rust", false).unwrap();
        assert_eq!(result, "hello rust");
    }

    #[test]
    fn test_replace_regex() {
        let result = replace("hello 123 world 456", r"\d+", "NUM", true).unwrap();
        assert_eq!(result, "hello NUM world NUM");
    }

    #[test]
    fn test_sed_simple() {
        let result = sed("hello world", "s/world/rust/").unwrap();
        assert_eq!(result, "hello rust");
    }

    #[test]
    fn test_sed_global() {
        let result = sed("hello 123 world 456", "s/\\d+/X/g").unwrap();
        assert_eq!(result, "hello X world X");
    }
}
