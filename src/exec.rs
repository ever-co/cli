use std::process::Command;

use crate::error::RouterResult;

pub fn exec_binary(binary: std::path::PathBuf, args: Vec<String>) -> RouterResult<()> {
    let mut command = Command::new(binary);
    command.args(args);
    #[cfg(unix)]
    {
        // Make the product the foreground process. Its shutdown handler must get
        // the interrupt and finish draining before callers observe an exit.
        use std::os::unix::process::CommandExt;
        Err(command.exec().into())
    }
    #[cfg(not(unix))]
    {
        let status = command.status()?;
        std::process::exit(status.code().unwrap_or(1));
    }
}
