use kvdb::{Command, CommandParseError};

#[test]
fn parse_set() {
    let result = "SET name Brandon".parse::<Command>();

    assert_eq!(
        result,
        Ok(Command::Set {
            key: b"name".to_vec(),
            value: b"Brandon".to_vec(),
        })
    );
}

#[test]
fn parse_get() {
    let result = "GET name".parse::<Command>();

    assert_eq!(result, Ok(Command::Get(b"name".to_vec())));
}

#[test]
fn parse_delete() {
    let result = "DELETE name".parse::<Command>();

    assert_eq!(result, Ok(Command::Delete(b"name".to_vec())));
}

#[test]
fn parse_contains() {
    let result = "CONTAINS name".parse::<Command>();

    assert_eq!(result, Ok(Command::Contains(b"name".to_vec())));
}

#[test]
fn parse_len() {
    let result = "LEN".parse::<Command>();

    assert_eq!(result, Ok(Command::Len));
}

#[test]
fn parse_help() {
    let result = "HELP".parse::<Command>();

    assert_eq!(result, Ok(Command::Help));
}

#[test]
fn parse_exit() {
    let result = "EXIT".parse::<Command>();

    assert_eq!(result, Ok(Command::Exit));
}

#[test]
fn parse_lowercase_command() {
    let result = "get name".parse::<Command>();

    assert_eq!(result, Ok(Command::Get(b"name".to_vec())));
}

#[test]
fn parse_mixed_case_command() {
    let result = "gEt name".parse::<Command>();

    assert_eq!(result, Ok(Command::Get(b"name".to_vec())));
}

#[test]
fn parse_extra_whitespace() {
    let result = "  GET   \tname  ".parse::<Command>();

    assert_eq!(result, Ok(Command::Get(b"name".to_vec())));
}

#[test]
fn parse_empty_input() {
    let result = "".parse::<Command>();

    assert_eq!(result, Err(CommandParseError::EmptyInput));
}

#[test]
fn parse_whitespace_only() {
    let result = "    ".parse::<Command>();

    assert_eq!(result, Err(CommandParseError::EmptyInput));
}

#[test]
fn parse_unknown_command() {
    let result = "UPDATE".parse::<Command>();

    assert_eq!(
        result,
        Err(CommandParseError::UnknownCommand("UPDATE".to_string()))
    );
}

#[test]
fn parse_missing_arguments() {
    let result = "SET name".parse::<Command>();

    assert_eq!(
        result,
        Err(CommandParseError::InvalidArgumentCount {
            command: "SET".to_string(),
            expected: 2,
            actual: 1,
        })
    );
}

#[test]
fn parse_extra_arguments() {
    let result = "GET name city".parse::<Command>();

    assert_eq!(
        result,
        Err(CommandParseError::InvalidArgumentCount {
            command: "GET".to_string(),
            expected: 1,
            actual: 2,
        })
    );
}

#[test]
fn parse_unexpected_arguments() {
    let result = "LEN name".parse::<Command>();

    assert_eq!(
        result,
        Err(CommandParseError::InvalidArgumentCount {
            command: "LEN".to_string(),
            expected: 0,
            actual: 1,
        })
    );
}

#[test]
fn parse_preserves_argument_case() {
    let result = "sEt MyKey MyValue".parse::<Command>();

    assert_eq!(
        result,
        Ok(Command::Set {
            key: b"MyKey".to_vec(),
            value: b"MyValue".to_vec(),
        })
    );
}
