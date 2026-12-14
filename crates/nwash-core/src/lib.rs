mod parser;
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Empty,
    Text(String),
    Table { columns: Vec<String>, rows: Vec<Vec<String>> },
}
impl Value {
    pub fn text(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Text(s) => s.clone(),
            Self::Table { columns, rows } => {
                let mut out = columns.join("\t");
                out.push('\n');
                for row in rows {
                    out.push_str(&row.join("\t"));
                    out.push('\n');
                }
                out
            }
        }
    }
}

#[derive(Debug)]
pub struct Outcome {
    pub value: Value,
    pub error: Option<String>,
    pub status: i32,
    pub exit: bool,
}
impl Outcome {
    pub fn ok(value: Value) -> Self {
        Self { value, error: None, status: 0, exit: false }
    }
    pub fn fail(status: i32, message: impl Into<String>) -> Self {
        Self { value: Value::Empty, error: Some(message.into()), status, exit: false }
    }
}

pub struct Session {
    pub cwd: PathBuf,
    pub previous_cwd: Option<PathBuf>,
    pub home: PathBuf,
    pub vars: BTreeMap<String, String>,
    pub status: i32,
}
impl Session {
    pub fn new(cwd: PathBuf, home: PathBuf, vars: BTreeMap<String, String>) -> Self {
        Self { cwd, previous_cwd: None, home, vars, status: 0 }
    }
    pub fn resolve(&self, path: &str) -> PathBuf {
        let p = PathBuf::from(path);
        if p.is_absolute() { p } else { self.cwd.join(p) }
    }
    pub fn variable(&self, name: &str) -> String {
        match name {
            "?" => self.status.to_string(),
            "PWD" => self.cwd.to_string_lossy().into_owned(),
            "HOME" => self.home.to_string_lossy().into_owned(),
            "OLDPWD" => self.previous_cwd.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            _ => self.vars.get(name).cloned().unwrap_or_default(),
        }
    }
}

pub type Handler = fn(&mut Session, &[String], Value) -> Outcome;
pub struct Command {
    pub name: &'static str,
    pub usage: &'static str,
    pub handler: Handler,
}
#[derive(Default)]
pub struct Registry {
    commands: BTreeMap<&'static str, Command>,
}
impl Registry {
    pub fn register(&mut self, command: Command) -> Result<(), String> {
        if command.name == "help" || self.commands.contains_key(command.name) {
            return Err(format!("Comando duplicado o reservado: {}", command.name));
        }
        self.commands.insert(command.name, command);
        Ok(())
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once("help").chain(self.commands.keys().copied())
    }
    fn invoke(&self, session: &mut Session, words: &[String], input: Value) -> Outcome {
        if words[0] == "help" {
            return match words.get(1) {
                None => Outcome::ok(Value::Table {
                    columns: vec!["Comando".into(), "Uso".into()],
                    rows: std::iter::once(vec!["help".into(), "help [comando]".into()])
                        .chain(self.commands.values().map(|c| vec![c.name.into(), c.usage.into()])).collect(),
                }),
                Some(name) if name == "help" => Outcome::ok(Value::Text("help [comando]\n".into())),
                Some(name) => match self.commands.get(name.as_str()) {
                    Some(c) => Outcome::ok(Value::Text(format!("{}\n", c.usage))),
                    None => Outcome::fail(127, format!("Comando no disponible: {name}")),
                }
            };
        }
        match self.commands.get(words[0].as_str()) {
            Some(c) => (c.handler)(session, &words[1..], input),
            None => Outcome::fail(127, format!("Comando interno no disponible: {}. Nwash no ejecuta programas externos.", words[0])),
        }
    }
    pub fn evaluate(&self, session: &mut Session, line: &str) -> Outcome {
        let pipeline = match parser::parse(line) {
            Ok(p) => p,
            Err(e) => { session.status = 2; return Outcome::fail(2, e); }
        };
        let mut out = Outcome::ok(Value::Empty);
        for command in pipeline {
            let words: Vec<String> = command.iter().map(|w| w.expand(session)).collect();
            if words.len() == 1 {
                if let Some((k, v)) = words[0].split_once('=') {
                    if valid_name(k) && !matches!(k, "PWD" | "HOME" | "OLDPWD") {
                        session.vars.insert(k.to_owned(), v.to_owned());
                        out = Outcome::ok(Value::Empty);
                        session.status = 0;
                        continue;
                    }
                }
            }
            out = self.invoke(session, &words, out.value);
            session.status = out.status;
            if out.status != 0 || out.exit { break; }
        }
        out
    }
}

pub fn valid_name(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c == '_' || c.is_ascii_alphabetic())
        && chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
}
