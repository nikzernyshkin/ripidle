use std::process::{Child, Command};

pub fn launch(cmd: String) -> Result<Child, std::io::Error> {
    Command::new(cmd).spawn()
}
