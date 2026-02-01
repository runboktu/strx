use crate::error::Result;

pub fn to_uppercase(input: &str) -> Result<String> {
    Ok(input.to_uppercase())
}

pub fn to_lowercase(input: &str) -> Result<String> {
    Ok(input.to_lowercase())
}

pub fn to_title_case(input: &str) -> Result<String> {
    let mut result = String::new();
    let mut capitalize_next = true;

    for c in input.chars() {
        if c.is_whitespace() {
            result.push(c);
            capitalize_next = true;
        } else if capitalize_next {
            result.extend(c.to_uppercase());
            capitalize_next = false;
        } else {
            result.extend(c.to_lowercase());
        }
    }

    Ok(result)
}

pub fn to_snake_case(input: &str) -> Result<String> {
    let mut result = String::new();
    let mut prev_is_upper = false;
    let mut prev_is_underscore = false;

    for c in input.chars() {
        if c.is_uppercase() {
            if !prev_is_upper && !prev_is_underscore && !result.is_empty() {
                result.push('_');
            }
            result.extend(c.to_lowercase());
            prev_is_upper = true;
            prev_is_underscore = false;
        } else if c == '-' || c == ' ' {
            if !prev_is_underscore && !result.is_empty() {
                result.push('_');
            }
            prev_is_upper = false;
            prev_is_underscore = true;
        } else if c == '_' {
            result.push('_');
            prev_is_upper = false;
            prev_is_underscore = true;
        } else {
            result.push(c);
            prev_is_upper = false;
            prev_is_underscore = false;
        }
    }

    Ok(result)
}

pub fn to_kebab_case(input: &str) -> Result<String> {
    let snake = to_snake_case(input)?;
    Ok(snake.replace('_', "-"))
}

pub fn to_camel_case(input: &str) -> Result<String> {
    let pascal = to_pascal_case(input)?;
    let mut chars = pascal.chars();
    if let Some(first) = chars.next() {
        let mut result = String::new();
        result.extend(first.to_lowercase());
        result.extend(chars);
        Ok(result)
    } else {
        Ok(pascal)
    }
}

pub fn to_pascal_case(input: &str) -> Result<String> {
    let mut result = String::new();
    let mut capitalize_next = true;

    for c in input.chars() {
        if c == '_' || c == '-' || c.is_whitespace() {
            capitalize_next = true;
        } else if capitalize_next {
            result.extend(c.to_uppercase());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }

    Ok(result)
}

pub fn to_constant_case(input: &str) -> Result<String> {
    Ok(to_snake_case(input)?.to_uppercase())
}

pub fn trim(input: &str, start: bool, end: bool) -> Result<String> {
    match (start, end) {
        (true, true) => Ok(input.trim().to_string()),
        (true, false) => Ok(input.trim_start().to_string()),
        (false, true) => Ok(input.trim_end().to_string()),
        (false, false) => Ok(input.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uppercase() {
        assert_eq!(to_uppercase("hello").unwrap(), "HELLO");
        assert_eq!(to_uppercase("Hello World").unwrap(), "HELLO WORLD");
    }

    #[test]
    fn test_lowercase() {
        assert_eq!(to_lowercase("HELLO").unwrap(), "hello");
        assert_eq!(to_lowercase("Hello World").unwrap(), "hello world");
    }

    #[test]
    fn test_title_case() {
        assert_eq!(to_title_case("hello world").unwrap(), "Hello World");
        assert_eq!(to_title_case("HELLO WORLD").unwrap(), "Hello World");
    }

    #[test]
    fn test_snake_case() {
        assert_eq!(to_snake_case("helloWorld").unwrap(), "hello_world");
        assert_eq!(to_snake_case("HelloWorld").unwrap(), "hello_world");
        assert_eq!(to_snake_case("hello-world").unwrap(), "hello_world");
        assert_eq!(to_snake_case("Hello World").unwrap(), "hello_world");
    }

    #[test]
    fn test_kebab_case() {
        assert_eq!(to_kebab_case("helloWorld").unwrap(), "hello-world");
        assert_eq!(to_kebab_case("HelloWorld").unwrap(), "hello-world");
        assert_eq!(to_kebab_case("hello_world").unwrap(), "hello-world");
    }

    #[test]
    fn test_camel_case() {
        assert_eq!(to_camel_case("hello_world").unwrap(), "helloWorld");
        assert_eq!(to_camel_case("hello-world").unwrap(), "helloWorld");
    }

    #[test]
    fn test_pascal_case() {
        assert_eq!(to_pascal_case("hello_world").unwrap(), "HelloWorld");
        assert_eq!(to_pascal_case("hello-world").unwrap(), "HelloWorld");
    }

    #[test]
    fn test_constant_case() {
        assert_eq!(to_constant_case("helloWorld").unwrap(), "HELLO_WORLD");
        assert_eq!(to_constant_case("hello-world").unwrap(), "HELLO_WORLD");
    }

    #[test]
    fn test_trim() {
        assert_eq!(trim("  hello  ", true, true).unwrap(), "hello");
        assert_eq!(trim("  hello  ", true, false).unwrap(), "hello  ");
        assert_eq!(trim("  hello  ", false, true).unwrap(), "  hello");
    }
}
