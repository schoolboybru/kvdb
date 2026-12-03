use kvdb::{Command, CommandResponse, StorageEngine, execute};

#[test]
fn execute_set() {
    let mut engine = StorageEngine::new();

    let command = Command::Set {
        key: b"name".to_vec(),
        value: b"Brandon".to_vec(),
    };

    let response = execute(&mut engine, command);

    assert_eq!(response, CommandResponse::Ok);
}

#[test]
fn execute_get() {
    let mut engine = StorageEngine::new();

    let set = Command::Set {
        key: b"name".to_vec(),
        value: b"Brandon".to_vec(),
    };

    execute(&mut engine, set);

    let command = Command::Get(b"name".to_vec());

    let response = execute(&mut engine, command);

    assert_eq!(response, CommandResponse::Value(Some(b"Brandon".to_vec())));
}

#[test]
fn execute_get_missing() {
    let mut engine = StorageEngine::new();

    let command = Command::Get(b"name".to_vec());

    let response = execute(&mut engine, command);

    assert_eq!(response, CommandResponse::Value(None));
}

#[test]
fn execute_delete() {
    let mut engine = StorageEngine::new();

    let set = Command::Set {
        key: b"name".to_vec(),
        value: b"Brandon".to_vec(),
    };

    execute(&mut engine, set);

    let delete = Command::Delete(b"name".to_vec());

    let delete_response = execute(&mut engine, delete);

    assert_eq!(delete_response, CommandResponse::Boolean(true));
}

#[test]
fn execute_delete_missing() {
    let mut engine = StorageEngine::new();

    let delete = Command::Delete(b"name".to_vec());

    let delete_response = execute(&mut engine, delete);

    assert_eq!(delete_response, CommandResponse::Boolean(false));
}

#[test]
fn execute_contains() {
    let mut engine = StorageEngine::new();

    let set = Command::Set {
        key: b"name".to_vec(),
        value: b"Brandon".to_vec(),
    };

    execute(&mut engine, set);

    let contains = Command::Contains(b"name".to_vec());

    let contains_response = execute(&mut engine, contains);

    assert_eq!(contains_response, CommandResponse::Boolean(true));
}

#[test]
fn execute_contains_missing() {
    let mut engine = StorageEngine::new();

    let contains = Command::Contains(b"name".to_vec());

    let contains_response = execute(&mut engine, contains);

    assert_eq!(contains_response, CommandResponse::Boolean(false));
}

#[test]
fn execute_len() {
    let mut engine = StorageEngine::new();

    let len_1 = Command::Len;

    let response_1 = execute(&mut engine, len_1);

    assert_eq!(response_1, CommandResponse::Count(0));

    let set = Command::Set {
        key: b"name".to_vec(),
        value: b"Brandon".to_vec(),
    };

    execute(&mut engine, set);

    let len_2 = Command::Len;

    let response_2 = execute(&mut engine, len_2);

    assert_eq!(response_2, CommandResponse::Count(1));
}

#[test]
fn execute_help() {
    let mut engine = StorageEngine::new();

    let help = Command::Help;

    let help_response = execute(&mut engine, help);

    assert_eq!(help_response, CommandResponse::Help);
}

#[test]
fn execute_exit() {
    let mut engine = StorageEngine::new();

    let exit = Command::Exit;

    let exit_response = execute(&mut engine, exit);

    assert_eq!(exit_response, CommandResponse::Exit);
}

#[test]
fn execute_response_owns_value() {
    let mut engine = StorageEngine::new();

    let set = Command::Set {
        key: b"name".to_vec(),
        value: b"Brandon".to_vec(),
    };

    execute(&mut engine, set);

    let get = Command::Get(b"name".to_vec());

    let get_response = execute(&mut engine, get);

    engine.set(b"name".to_vec(), b"John".to_vec());

    let get_2 = Command::Get(b"name".to_vec());

    let get_2_response = execute(&mut engine, get_2);

    assert_eq!(
        get_response,
        CommandResponse::Value(Some(b"Brandon".to_vec()))
    );

    assert_eq!(
        get_2_response,
        CommandResponse::Value(Some(b"John".to_vec()))
    );
}
