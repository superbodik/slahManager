use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const POLL: Duration = Duration::from_millis(200);

pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub fn run(program: &str, arguments: &[&str]) -> std::io::Result<Output> {
    let output = Command::new(program).args(arguments).creation_flags(CREATE_NO_WINDOW).output()?;
    Ok(convert(output))
}

pub fn run_with_timeout(program: &str, arguments: &[&str], timeout: Duration) -> std::io::Result<Output> {
    let mut child = Command::new(program)
        .args(arguments)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let started = Instant::now();
    while child.try_wait()?.is_none() {
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, format!("{program} did not finish in time")));
        }
        std::thread::sleep(POLL);
    }

    Ok(convert(child.wait_with_output()?))
}

fn convert(output: std::process::Output) -> Output {
    Output {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}
