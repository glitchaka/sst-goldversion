use crate::Session;
#[derive(Default)]
pub struct Word(Vec<Part>);
enum Part { Literal(String), Variable(String) }
impl Word {
    fn literal(&mut self, c: char) {
        if let Some(Part::Literal(s)) = self.0.last_mut() { s.push(c); }
        else { self.0.push(Part::Literal(c.to_string())); }
    }
    pub fn expand(&self, session: &Session) -> String {
        let mut s = String::new();
        for part in &self.0 {
            match part {
                Part::Literal(v) => s.push_str(v),
                Part::Variable(k) => s.push_str(&session.variable(k)),
            }
        }
        s
    }
}
pub fn parse(line: &str) -> Result<Vec<Vec<Word>>, String> {
    let mut chars = line.chars().peekable();
    let mut quote = None;
    let mut word = Word::default();
    let mut started = false;
    let mut command = Vec::new();
    let mut pipeline = Vec::new();
    while let Some(c) = chars.next() {
        match c {
            '\'' if quote != Some('"') => { quote = if quote.is_none() { Some(c) } else { None }; started = true; }
            '"' if quote != Some('\'') => { quote = if quote.is_none() { Some(c) } else { None }; started = true; }
            '\\' if quote != Some('\'') => {
                // Preserve Windows path separators, escaping only shell metacharacters.
                if matches!(chars.peek(), Some(' ' | '\t' | '"' | '\'' | '$' | '|')) {
                    word.literal(chars.next().unwrap());
                } else { word.literal(c); }
                started = true;
            }
            '$' if quote != Some('\'') => {
                let mut name = String::new();
                if chars.peek() == Some(&'{') {
                    chars.next();
                    loop {
                        match chars.next() {
                            Some('}') => break,
                            Some(ch) => name.push(ch),
                            None => return Err("Expansión sin cerrar".into()),
                        }
                    }
                    if !crate::valid_name(&name) && name != "?" { return Err("Variable inválida".into()); }
                } else if chars.peek() == Some(&'?') {
                    chars.next(); name.push('?');
                } else if matches!(chars.peek(), Some(ch) if ch.is_ascii_alphabetic() || *ch == '_') {
                    while matches!(chars.peek(), Some(ch) if ch.is_ascii_alphanumeric() || *ch == '_') {
                        name.push(chars.next().unwrap());
                    }
                }
                if name.is_empty() { word.literal('$'); }
                else { word.0.push(Part::Variable(name)); }
                started = true;
            }
            '|' if quote.is_none() => {
                if started { command.push(std::mem::take(&mut word)); started = false; }
                if command.is_empty() { return Err("Pipeline sin comando".into()); }
                pipeline.push(std::mem::take(&mut command));
            }
            '#' if quote.is_none() && !started => break,
            ';' | '&' | '<' | '>' | '\x60' if quote.is_none() => return Err(format!("Operador no implementado: {c}")),
            c if c.is_whitespace() && quote.is_none() => {
                if started { command.push(std::mem::take(&mut word)); started = false; }
            }
            c => { word.literal(c); started = true; }
        }
    }
    if quote.is_some() { return Err("Comillas sin cerrar".into()); }
    if started { command.push(word); }
    if command.is_empty() && !pipeline.is_empty() { return Err("Pipeline incompleto".into()); }
    if !command.is_empty() { pipeline.push(command); }
    Ok(pipeline)
}
