use std::ffi::OsString;
use std::io::{Error, ErrorKind};
use std::process::{Child, Command};

use lexopt::Arg::{Long, Short};
use lexopt::Parser;

pub struct CliArgs {
    pub config: Option<OsString>,
    pub help: bool,
}

pub fn launch(cmd: String) -> Result<Child, Error> {
    let args = shell_words::split(&cmd).map_err(|e| Error::new(ErrorKind::InvalidInput, e))?;

    let (program, args) = args
        .split_first()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "config error: empty command"))?;

    Command::new(program).args(args).spawn()
}

pub fn parse_args() -> Result<CliArgs, lexopt::Error> {
    let mut config = None;
    let mut help = false;
    let mut parser = Parser::from_env();
    while let Some(arg) = parser.next()? {
        match arg {
            Short('h') | Long("help") => {
                help = true;
            }
            Short('c') | Long("config") => config = Some(parser.value()?),
            _ => return Err(arg.unexpected()),
        }
    }
    Ok(CliArgs { config, help })
}
