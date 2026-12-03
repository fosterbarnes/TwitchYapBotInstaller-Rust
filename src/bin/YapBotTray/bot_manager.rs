use std::process::{Command, Stdio};
use std::path::PathBuf;
use std::env;
use std::time::Duration;

use yap_bot_installer::bot_process;
use yap_bot_installer::log_and_print;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Get the path to the MarkovChainBot directory
pub fn get_markovchain_path() -> PathBuf {
    let appdata = env::var("APPDATA").unwrap_or_else(|_| "".to_string());
    PathBuf::from(format!("{}\\YapBot\\TwitchMarkovChain", appdata))
}

/// Running MarkovChainBot.py PIDs; logs and returns none if the process query fails
fn bot_pids() -> Vec<u32> {
    bot_process::find_bot_pids().unwrap_or_else(|e| {
        log_and_print!("ERROR: Could not look up bot processes: {}", e);
        Vec::new()
    })
}

/// Check if the MarkovChainBot Python process is running
pub fn is_bot_running() -> bool {
    match bot_pids().first() {
        Some(pid) => {
            log_and_print!("Found running bot process with PID: {}", pid);
            true
        }
        None => {
            log_and_print!("No running bot process found");
            false
        }
    }
}

/// Start the MarkovChainBot Python process
pub fn start_bot() -> Result<(), Box<dyn std::error::Error>> {
    let markovchain_path = get_markovchain_path();
    let bot_script = markovchain_path.join("MarkovChainBot.py");
    
    if !bot_script.exists() {
        log_and_print!("ERROR: MarkovChainBot.py not found at {}", bot_script.display());
        return Err("MarkovChainBot.py not found".into());
    }
    
    log_and_print!("Starting bot from directory: {}", markovchain_path.display());
    
    // Check if bot is already running
    if is_bot_running() {
        log_and_print!("Bot is already running");
        return Ok(());
    }
    
    // Start the Python bot process with proper output handling
    let child = Command::new("python")
        .arg("MarkovChainBot.py")
        .current_dir(&markovchain_path)
        .stdout(Stdio::null())  // Don't capture stdout to avoid blocking
        .stderr(Stdio::null())  // Don't capture stderr to avoid blocking
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    
    log_and_print!("Yap Bot has been started (PID: {})", child.id());
    
    // Give the process a moment to start up
    std::thread::sleep(Duration::from_millis(500));
    
    // Verify the bot started successfully
    if is_bot_running() {
        log_and_print!("Bot started successfully and is running");
    } else {
        log_and_print!("WARNING: Bot process started but may not be running properly");
    }
    
    Ok(())
}

/// Kill all Python processes running MarkovChainBot.py (comprehensive cleanup)
/// This ensures no Python bot processes are left running, regardless of tracking
pub fn kill_all_markovchain_processes() {
    log_and_print!("[CLEANUP] Searching for all MarkovChainBot.py processes...");
    for pid in bot_pids() {
        log_and_print!("[CLEANUP] Found MarkovChainBot.py process with PID: {}, killing it", pid);
        let _ = bot_process::kill_process_tree(pid);
    }
}

/// Stop the MarkovChainBot Python process
pub fn stop_bot() -> Result<(), Box<dyn std::error::Error>> {
    // Find and kill any Python processes running MarkovChainBot.py
    for pid in bot_pids() {
        if let Ok(out) = bot_process::kill_process_tree(pid) {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                log_and_print!("taskkill output: {}", line.trim());
            }
        }
    }

    log_and_print!("Yap Bot has been destroyed by your own hands...");
    
    Ok(())
}
