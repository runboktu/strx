use crate::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum CountWhat {
    Words,
    Lines,
    Chars,
    Bytes,
    Graphemes,
}

pub fn len(
    input: &str,
    count_bytes: bool,
    count_chars: bool,
    count_graphemes: bool,
) -> Result<String> {
    if count_bytes {
        Ok(input.as_bytes().len().to_string())
    } else if count_chars {
        Ok(input.chars().count().to_string())
    } else if count_graphemes {
        #[cfg(feature = "advanced")]
        {
            Ok(
                unicode_segmentation::UnicodeSegmentation::graphemes(input, true)
                    .count()
                    .to_string(),
            )
        }

        #[cfg(not(feature = "advanced"))]
        {
            Ok(input.chars().count().to_string())
        }
    } else {
        Ok(input.len().to_string())
    }
}

pub fn width(input: &str) -> Result<String> {
    let mut width = 0;
    for c in input.chars() {
        if c.is_ascii() {
            width += 1;
        } else {
            width += 2;
        }
    }
    Ok(width.to_string())
}

pub fn count(input: &str, what: &CountWhat) -> Result<String> {
    match what {
        CountWhat::Words => Ok(input.split_whitespace().count().to_string()),
        CountWhat::Lines => Ok(input.lines().count().to_string()),
        CountWhat::Chars => Ok(input.chars().count().to_string()),
        CountWhat::Bytes => Ok(input.as_bytes().len().to_string()),
        CountWhat::Graphemes => {
            #[cfg(feature = "advanced")]
            {
                Ok(
                    unicode_segmentation::UnicodeSegmentation::graphemes(input, true)
                        .count()
                        .to_string(),
                )
            }

            #[cfg(not(feature = "advanced"))]
            {
                Ok(input.chars().count().to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_len_bytes() {
        assert_eq!(len("hello", true, false, false).unwrap(), "5");
        assert_eq!(len("你好", true, false, false).unwrap(), "6");
    }

    #[test]
    fn test_len_chars() {
        assert_eq!(len("hello", false, true, false).unwrap(), "5");
        assert_eq!(len("你好", false, true, false).unwrap(), "2");
    }

    #[test]
    fn test_width() {
        assert_eq!(width("hello").unwrap(), "5");
        assert_eq!(width("你好").unwrap(), "4");
        assert_eq!(width("hi世界").unwrap(), "6");
    }

    #[test]
    fn test_count_words() {
        assert_eq!(count("hello world", &CountWhat::Words).unwrap(), "2");
        assert_eq!(count("  hello   world  ", &CountWhat::Words).unwrap(), "2");
    }

    #[test]
    fn test_count_lines() {
        assert_eq!(count("hello\nworld", &CountWhat::Lines).unwrap(), "2");
    }

    #[test]
    fn test_count_chars() {
        assert_eq!(count("hello", &CountWhat::Chars).unwrap(), "5");
        assert_eq!(count("你好", &CountWhat::Chars).unwrap(), "2");
    }

    #[test]
    fn test_count_bytes() {
        assert_eq!(count("hello", &CountWhat::Bytes).unwrap(), "5");
        assert_eq!(count("你好", &CountWhat::Bytes).unwrap(), "6");
    }
}
