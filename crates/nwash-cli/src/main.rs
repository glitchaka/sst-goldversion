use std::{collections::BTreeMap, env, io::{self, BufRead, Write}, path::PathBuf};
use nwash_core::{Outcome, Session};

fn emit(out: &Outcome) -> io::Result<()> {
    if let Some(e) = &out.error { writeln!(io::stderr().lock(), "{e}")?; }
    io::stdout().lock().write_all(out.value.text().as_bytes())
}
fn run() -> Result<i32, Box<dyn std::error::Error>> {
    let cwd = env::current_dir()?;
    let home = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")).map(PathBuf::from).unwrap_or_else(||cwd.clone());
    let mut session = Session::new(cwd, home, BTreeMap::new());
    let registry = nwash_native::registry().map_err(io::Error::other)?;
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len()==2 && args[0]=="-c" {
        let out=registry.evaluate(&mut session,&args[1]); emit(&out)?; return Ok(out.status);
    }
    if !args.is_empty() { eprintln!("Uso: nwash [-c COMANDO]"); return Ok(2); }
    let stdin=io::stdin();
    let mut input=stdin.lock();
    loop {
        print!("nwash {} > ",session.cwd.display());
        io::stdout().flush()?;
        let mut line=String::new();
        if input.read_line(&mut line)?==0 { break; }
        let out=registry.evaluate(&mut session,&line);
        emit(&out)?;
        if out.exit { return Ok(out.status); }
    }
    Ok(session.status)
}
fn main() {
    let status=match run() { Ok(s)=>s,Err(e)=>{eprintln!("Nwash: {e}");1} };
    std::process::exit(status);
}
