//! YapBot Installer Library Root
//!
//! This file exposes shared modules and utilities for all YapBot applications (Installer, TwitchYapBot, YapBotUpdater).
//!
//! Common modules (e.g., config, center_window) are made available to all binaries from here.

pub mod bubbles;
pub mod data_structures;
pub mod python_manager;
pub mod center_window;
pub mod config;
pub mod log_util;
#[cfg(windows)]
pub mod bot_process;