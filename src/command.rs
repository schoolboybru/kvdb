use std::{fmt, str::FromStr};

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Set { key: Vec<u8>, value: Vec<u8> },
    Get(Vec<u8>),
    Delete(Vec<u8>),
    Contains(Vec<u8>),
    Len,
    Help,
    Exit,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CommandParseError {
    EmptyInput,
    UnknownCommand(String),
    InvalidArgumentCount {
        command: String,
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for CommandParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "Input cannot be empty"),
            Self::UnknownCommand(command) => write!(f, "Unknown command: {command}"),
            Self::InvalidArgumentCount {
                command,
                expected,
                actual,
            } => write!(
                f,
                "{command} expects {expected} arguments, but received {actual}"
            ),
        }
    }
}

impl std::error::Error for CommandParseError {}

impl FromStr for Command {
    type Err = CommandParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut iter = s.split_whitespace();

        let command = iter
            .next()
            .ok_or(CommandParseError::EmptyInput)?
            .to_ascii_uppercase();

        let args: Vec<&str> = iter.collect();

        match command.as_str() {
            "SET" => {
                validate_arg_count(&command, 2, args.len())?;

                let key = args[0].as_bytes().to_vec();
                let value = args[1].as_bytes().to_vec();

                Ok(Command::Set { key, value })
            }
            "GET" => {
                validate_arg_count(&command, 1, args.len())?;

                let key = args[0].as_bytes().to_vec();

                Ok(Command::Get(key))
            }
            "DELETE" => {
                validate_arg_count(&command, 1, args.len())?;

                let key = args[0].as_bytes().to_vec();

                Ok(Command::Delete(key))
            }
            "CONTAINS" => {
                validate_arg_count(&command, 1, args.len())?;

                let key = args[0].as_bytes().to_vec();

                Ok(Command::Contains(key))
            }
            "LEN" => {
                validate_arg_count(&command, 0, args.len())?;

                Ok(Command::Len)
            }
            "HELP" => {
                validate_arg_count(&command, 0, args.len())?;

                Ok(Command::Help)
            }
            "EXIT" => {
                validate_arg_count(&command, 0, args.len())?;

                Ok(Command::Exit)
            }
            _ => Err(CommandParseError::UnknownCommand(command)),
        }
    }
}

fn validate_arg_count(
    command: &str,
    expected: usize,
    actual: usize,
) -> Result<(), CommandParseError> {
    if expected != actual {
        return Err(CommandParseError::InvalidArgumentCount {
            command: command.to_string(),
            expected,
            actual,
        });
    }
    Ok(())
}
