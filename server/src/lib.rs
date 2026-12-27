//! Rummarium server library. All logic lives here; `main.rs` only calls [`commands::execute`].

pub mod cli;
pub mod commands;
pub mod config;
pub mod library;
pub mod logging;
