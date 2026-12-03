//! Finding and killing MarkovChainBot.py processes, shared by TwitchYapBot and YapBotTray.
//!
//! Bot processes are found by their command line. WMIC is off by default on newer Windows 11,
//! so this queries the CIM process table through Windows PowerShell, which ships with Windows.

use std::io;
use std::os::windows::process::CommandExt;
use std::process::{Command, Output};

const CREATE_NO_WINDOW: u32 = 0x08000000;

/// PIDs of python.exe processes running MarkovChainBot.py.
const FIND_BOT_SCRIPT: &str = "Get-CimInstance Win32_Process -Filter 'Name = ''python.exe''' | \
    Where-Object { $_.CommandLine -like '*MarkovChainBot.py*' } | \
    ForEach-Object { $_.ProcessId }";

/// Returns the PIDs of all running MarkovChainBot.py processes.
pub fn find_bot_pids() -> io::Result<Vec<u32>> {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", FIND_BOT_SCRIPT])
        .creation_flags(CREATE_NO_WINDOW)
        .output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::new(io::ErrorKind::Other, format!("bot process query failed: {}", stderr.trim())));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect())
}

/// Force-kills a process and its children.
pub fn kill_process_tree(pid: u32) -> io::Result<Output> {
    Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F", "/T"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
}
