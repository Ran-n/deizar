/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:26.943418
+ Revised: 	2026/12/24 23:33:51.053756
*/

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Starts `program` on its own: no inherited input or output, and on Windows outside this
/// console and process group, so closing this copy doesn't close it. The error never names the
/// path: it is logged, and the path holds the user's name.
pub fn launch_detached(program: &Path, arguments: &[String]) -> io::Result<()> {
    launch_detached_pid(program, arguments).map(drop)
}

/// Like [`launch_detached`], and returns the new process id, so a note can name the process.
pub fn launch_detached_pid(program: &Path, arguments: &[String]) -> io::Result<u32> {
    launch_with(program, arguments, &[])
}

/// Like [`launch_detached_pid`], with `temp` as the new process's temporary folder: an installer unpacks itself
/// there and runs what it unpacked, so an administrator's needs one that only administrators write.
pub fn launch_detached_in(program: &Path, arguments: &[String], temp: &Path) -> io::Result<u32> {
    // Windows looks at TMP first and at TEMP after it; a program may read either.
    launch_with(program, arguments, &[("TMP", temp), ("TEMP", temp)])
}

fn launch_with(program: &Path, arguments: &[String], variables: &[(&str, &Path)]) -> io::Result<u32> {
    if !program.is_file() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "the program doesn't exist".to_owned()));
    }
    let mut command = Command::new(program);
    command.envs(variables.iter().copied());
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.spawn().map(|child| child.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn a_program_is_given_its_temporary_folder_under_both_names() {
        let folder = tempfile::tempdir().unwrap();
        let script = folder.path().join("say.cmd");
        let told = folder.path().join("told.txt");
        std::fs::write(
            &script,
            "@echo %TMP%>\"%~1.part\"\r\n@echo %TEMP%>>\"%~1.part\"\r\n@ren \"%~1.part\" told.txt\r\n",
        )
        .unwrap();
        let temp = folder.path().join("temp");
        launch_detached_in(&script, &[told.to_string_lossy().into_owned()], &temp).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !told.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let text = std::fs::read_to_string(&told).expect("the script's answer");
        let both: Vec<&str> = text.lines().map(str::trim).collect();
        assert_eq!(both, [temp.to_str().unwrap(); 2]);
    }

    #[test]
    fn a_missing_program_is_reported() {
        let error = launch_detached(Path::new("no/such/program"), &[]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!error.to_string().contains("such"), "{error}");
    }
}
