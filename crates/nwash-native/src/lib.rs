use nwash_core::{valid_name, Command, Outcome, Registry, Session, Value};
use std::{fs, io::{BufReader, Read}, path::Path};

const MAX_TEXT: u64 = 8 * 1024 * 1024;

pub fn registry() -> Result<Registry, String> {
    let mut r = Registry::default();
    for (name, usage, handler) in [
        ("echo", "echo [-n] [texto...]", echo as nwash_core::Handler),
        ("pwd", "pwd", pwd), ("cd", "cd [ruta|-]", cd),
        ("ls", "ls [ruta]", ls), ("cat", "cat [archivo...]", cat),
        ("grep", "grep [-i] patrón [archivo...]", grep),
        ("wc", "wc [archivo...]", wc),
        ("head", "head [-n N] [archivo...]", head),
        ("tail", "tail [-n N] [archivo...]", tail),
        ("env", "env", env), ("export", "export NOMBRE=VALOR", export),
        ("unset", "unset NOMBRE...", unset),
        ("true", "true", yes), (":", ":", yes), ("false", "false", no),
        ("exit", "exit [estado]", exit),
    ] { r.register(Command { name, usage, handler })?; }
    Ok(r)
}
fn txt(s: impl Into<String>) -> Outcome { Outcome::ok(Value::Text(s.into())) }
fn bad(s: impl Into<String>) -> Outcome { Outcome::fail(2, s) }
fn empty() -> Outcome { Outcome::ok(Value::Empty) }
fn echo(_: &mut Session, a: &[String], _: Value) -> Outcome {
    let n = a.first().is_some_and(|s| s == "-n");
    let mut s = a[usize::from(n)..].join(" ");
    if !n { s.push('\n'); }
    txt(s)
}
fn pwd(s: &mut Session, a: &[String], _: Value) -> Outcome {
    if !a.is_empty() { return bad("pwd"); }
    txt(format!("{}\n", s.cwd.display()))
}
fn cd(s: &mut Session, a: &[String], _: Value) -> Outcome {
    if a.len() > 1 { return bad("cd [ruta|-]"); }
    let path = match a.first().map(String::as_str) {
        None | Some("~") => s.home.clone(),
        Some("-") => match &s.previous_cwd {
            Some(p) => p.clone(), None => return Outcome::fail(1, "No existe OLDPWD"),
        },
        Some(p) => s.resolve(p),
    };
    match fs::canonicalize(&path) {
        Ok(p) if p.is_dir() => {
            s.previous_cwd = Some(std::mem::replace(&mut s.cwd, p));
            empty()
        }
        Ok(_) => Outcome::fail(1, "No es un directorio"),
        Err(e) => Outcome::fail(1, format!("{}: {e}", path.display())),
    }
}
fn ls(s: &mut Session, a: &[String], _: Value) -> Outcome {
    if a.len() > 1 { return bad("ls [ruta]"); }
    let path = a.first().map(|p| s.resolve(p)).unwrap_or_else(|| s.cwd.clone());
    let entries = match fs::read_dir(&path) {
        Ok(v) => v, Err(e) => return Outcome::fail(1, format!("{}: {e}", path.display())),
    };
    let mut rows = Vec::new();
    for e in entries {
        let e = match e { Ok(v) => v, Err(e) => return Outcome::fail(1, e.to_string()) };
        let m = match e.file_type() { Ok(v) => v, Err(e) => return Outcome::fail(1, e.to_string()) };
        rows.push(vec![e.file_name().to_string_lossy().into_owned(),
            if m.is_dir() { "DIR" } else if m.is_symlink() { "LINK" } else { "FILE" }.into()]);
    }
    rows.sort();
    Outcome::ok(Value::Table { columns: vec!["Nombre".into(), "Tipo".into()], rows })
}
fn read_text(path: &Path, remaining: u64) -> Result<String, String> {
    let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() { return Err("Solo archivos regulares".into()); }
    let mut bytes = Vec::new();
    BufReader::new(file).take(remaining + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > remaining { return Err("Límite de texto: 8 MiB".into()); }
    String::from_utf8(bytes).map_err(|_| format!("{}: se requiere texto UTF-8", path.display()))
}
fn input(s: &Session, a: &[String], v: Value) -> Result<String, String> {
    if a.is_empty() { return Ok(v.text()); }
    let mut out = String::new();
    for path in a {
        out.push_str(&read_text(&s.resolve(path), MAX_TEXT - out.len() as u64)?);
    }
    Ok(out)
}
fn cat(s: &mut Session, a: &[String], v: Value) -> Outcome {
    match input(s,a,v) { Ok(x) => txt(x), Err(e) => Outcome::fail(1,e) }
}
fn grep(s: &mut Session, a: &[String], v: Value) -> Outcome {
    let ignore = a.first().is_some_and(|x| x == "-i");
    let a = &a[usize::from(ignore)..];
    let Some(pattern) = a.first() else { return bad("grep [-i] patrón [archivo...]"); };
    let source = match input(s,&a[1..],v) { Ok(x) => x, Err(e) => return Outcome::fail(2,e) };
    let p = if ignore { pattern.to_lowercase() } else { pattern.clone() };
    let mut out = String::new();
    for line in source.lines() {
        if if ignore { line.to_lowercase().contains(&p) } else { line.contains(&p) } {
            out.push_str(line); out.push('\n');
        }
    }
    if out.is_empty() { Outcome { value: Value::Empty, error: None, status: 1, exit: false } } else { txt(out) }
}
fn wc(s: &mut Session, a: &[String], v: Value) -> Outcome {
    match input(s,a,v) {
        Ok(x) => Outcome::ok(Value::Table {
            columns: vec!["Líneas".into(),"Palabras".into(),"Bytes".into()],
            rows: vec![vec![x.bytes().filter(|b| *b==b'\n').count().to_string(), x.split_whitespace().count().to_string(), x.len().to_string()]],
        }), Err(e) => Outcome::fail(1,e),
    }
}
fn edges(s: &Session, a: &[String], v: Value, last: bool) -> Outcome {
    let (n, files) = if a.first().is_some_and(|x| x=="-n") {
        let Some(n) = a.get(1).and_then(|x| x.parse::<usize>().ok()) else { return bad("Se requiere -n N"); };
        (n,&a[2..])
    } else {(10,a)};
    let x = match input(s,files,v) { Ok(x)=>x, Err(e)=>return Outcome::fail(1,e) };
    let lines: Vec<_> = x.split_inclusive('\n').collect();
    if last { txt(lines[lines.len().saturating_sub(n)..].concat()) }
    else { txt(lines[..n.min(lines.len())].concat()) }
}
fn head(s: &mut Session,a: &[String],v: Value)->Outcome { edges(s,a,v,false) }
fn tail(s: &mut Session,a: &[String],v: Value)->Outcome { edges(s,a,v,true) }
fn env(s: &mut Session,a: &[String],_: Value)->Outcome {
    if !a.is_empty() { return bad("env"); }
    // Do not print inherited process secrets; only explicit session variables.
    Outcome::ok(Value::Table { columns: vec!["Variable".into(),"Valor".into()],
        rows: s.vars.iter().map(|(k,v)| vec![k.clone(),v.clone()]).collect() })
}
fn export(s: &mut Session,a: &[String],_: Value)->Outcome {
    if a.is_empty() { return bad("export NOMBRE=VALOR"); }
    let pairs: Option<Vec<_>> = a.iter().map(|x| x.split_once('=')
        .filter(|(k,_)| valid_name(k) && !matches!(*k,"PWD"|"HOME"|"OLDPWD"))).collect();
    let Some(pairs) = pairs else { return bad("Variable inválida o reservada"); };
    for (k,v) in pairs { s.vars.insert(k.into(),v.into()); }
    empty()
}
fn unset(s: &mut Session,a: &[String],_: Value)->Outcome {
    if a.is_empty() || a.iter().any(|k| !valid_name(k) || matches!(k.as_str(),"PWD"|"HOME"|"OLDPWD")) { return bad("unset NOMBRE..."); }
    for k in a { s.vars.remove(k); } empty()
}
fn yes(_: &mut Session,_: &[String],_: Value)->Outcome { empty() }
fn no(_: &mut Session,_: &[String],_: Value)->Outcome { Outcome { value: Value::Empty,error: None,status: 1,exit: false } }
fn exit(s: &mut Session,a: &[String],_: Value)->Outcome {
    if a.len()>1 { return bad("exit [estado]"); }
    let status = match a.first() { Some(x)=>match x.parse::<u8>() { Ok(n)=>i32::from(n),Err(_)=>return bad("Estado inválido") },None=>s.status };
    Outcome { value: Value::Empty,error: None,status,exit: true }
}
