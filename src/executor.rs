use crate::{Command, StorageEngine};

#[derive(Debug, PartialEq, Eq)]
pub enum CommandResponse {
    Ok,
    Value(Option<Vec<u8>>),
    Boolean(bool),
    Count(usize),
    Help,
    Exit,
}

pub fn execute(engine: &mut StorageEngine, command: Command) -> CommandResponse {
    match command {
        Command::Set { key, value } => {
            engine.set(key, value);
            CommandResponse::Ok
        }
        Command::Get(key) => CommandResponse::Value(engine.get(&key).map(|v| v.to_vec())),
        Command::Delete(key) => CommandResponse::Boolean(engine.delete(&key)),
        Command::Contains(key) => CommandResponse::Boolean(engine.contains(&key)),
        Command::Len => CommandResponse::Count(engine.len()),
        Command::Help => CommandResponse::Help,
        Command::Exit => CommandResponse::Exit,
    }
}
