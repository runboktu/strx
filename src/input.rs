use crate::error::{Error, Result};
use std::fs;
use std::io::{self, BufRead, Read};
use std::path::PathBuf;

pub enum InputSource {
    Stdin,
    Text(String),
    File(PathBuf),
    Mixed {
        stdin: Option<String>,
        args: Vec<String>,
    },
}

impl InputSource {
    pub fn from_cli(text: Option<String>, file: Option<PathBuf>) -> Self {
        if atty::is(atty::Stream::Stdin) {
            if let Some(text) = text {
                InputSource::Text(text)
            } else if let Some(file) = file {
                InputSource::File(file)
            } else {
                InputSource::Stdin
            }
        } else {
            let stdin = io::stdin()
                .lines()
                .collect::<io::Result<Vec<_>>>()
                .map(|v| v.join("\n"))
                .ok();

            if let Some(text) = text {
                InputSource::Mixed {
                    stdin,
                    args: vec![text],
                }
            } else if let Some(file) = file {
                InputSource::Mixed {
                    stdin,
                    args: vec![fs::read_to_string(&file).unwrap_or_default()],
                }
            } else {
                InputSource::Text(stdin.unwrap_or_default())
            }
        }
    }

    pub fn read_all(&self) -> Result<Vec<String>> {
        match self {
            InputSource::Stdin => {
                let stdin = io::stdin();
                let reader = stdin.lock();
                reader
                    .lines()
                    .map(|r| r.map_err(|e| Error::Io(e.to_string())))
                    .collect()
            }
            InputSource::Text(text) => Ok(text.lines().map(String::from).collect()),
            InputSource::File(path) => {
                let content = fs::read_to_string(path).map_err(|e| {
                    Error::Io(format!("Failed to read file {}: {}", path.display(), e))
                })?;
                Ok(content.lines().map(String::from).collect())
            }
            InputSource::Mixed { stdin, args } => {
                let mut lines = Vec::new();
                if let Some(s) = stdin {
                    lines.extend(s.lines().map(String::from));
                }
                lines.extend(args.iter().cloned());
                Ok(lines)
            }
        }
    }

    pub fn read_single(&self) -> Result<String> {
        match self {
            InputSource::Stdin => {
                let mut buffer = String::new();
                io::stdin()
                    .read_to_string(&mut buffer)
                    .map_err(|e| Error::Io(e.to_string()))?;
                Ok(buffer.trim_end_matches('\n').to_string())
            }
            InputSource::Text(text) => Ok(text.clone()),
            InputSource::File(path) => {
                let content = fs::read_to_string(path).map_err(|e| {
                    Error::Io(format!("Failed to read file {}: {}", path.display(), e))
                })?;
                Ok(content.trim_end_matches('\n').to_string())
            }
            InputSource::Mixed { stdin, args } => {
                let mut result = String::new();
                if let Some(s) = stdin {
                    result.push_str(s);
                }
                for arg in args {
                    if !result.is_empty() {
                        result.push('\n');
                    }
                    result.push_str(arg);
                }
                Ok(result)
            }
        }
    }
}
