use std::ffi::OsString;
use std::io::{self, Error, ErrorKind};
use std::process::{Child, Command};

use lexopt::Arg::{Long, Short, Value};
use lexopt::Parser;

pub struct CliArgs {
    pub message: Option<OsString>,
    pub config: Option<OsString>,
    pub help: bool,
    pub version: bool,
}

pub fn launch(cmd: String) -> Result<Child, Error> {
    let args = shell_words::split(&cmd).map_err(|e| Error::new(ErrorKind::InvalidInput, e))?;

    let (program, args) = args
        .split_first()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "config error: empty command"))?;

    Command::new(program).args(args).spawn()
}

pub fn parse_args() -> Result<CliArgs, lexopt::Error> {
    let mut message = None;
    let mut config = None;
    let mut help = false;
    let mut version = false;
    let mut parser = Parser::from_env();
    while let Some(arg) = parser.next()? {
        match arg {
            //Value(msg) if msg == "msg" => message = Some(parser.value()?),
            Value(msg) if msg == "msg" => {
                let val = parser.value()?;
                if val == "reload" {
                    message = Some(val)
                } else if val == "load" {
                    let target = parser.value()?;
                    let mut combined = OsString::from("load ");
                    combined.push(target);
                    message = Some(combined);
                } else {
                    eprint!("Unresolved reference");
                    std::process::exit(1)
                }
            }
            Short('h') | Long("help") => {
                help = true;
            }
            Short('c') | Long("config") => config = Some(parser.value()?),
            Short('v') | Long("version") => {
                version = true;
            }
            _ => return Err(arg.unexpected()),
        }
    }
    Ok(CliArgs {
        message,
        config,
        help,
        version,
    })
}

pub fn resolve(custom: &str) -> io::Result<String> {
    let expanded = shellexpand::full(&custom).map_err(|e| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("e: {}: {}", e.var_name, e.cause),
        )
    })?;
    Ok(expanded.into_owned())
}
