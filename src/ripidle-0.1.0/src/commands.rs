use std::io::{Error, ErrorKind};
use std::process::{Child, Command};

pub fn launch(cmd: String) -> Result<Child, Error> {
    let args = shell_words::split(&cmd).map_err(|e| Error::new(ErrorKind::InvalidInput, e))?;

    let (program, args) = args
        .split_first()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "config error: empty command"))?;

    Command::new(program).args(args).spawn()
}
