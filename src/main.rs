// No console window next to the terminal, but keep one in debug builds for messages.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod canvas;
mod config;
mod crop;
mod draw;
mod font;
mod keys;
mod options;
mod session;
mod strip;
mod tab;
mod tabs;
mod theme;
mod title;
mod view;
mod win32;

use winit::event_loop::EventLoop;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let options = options::parse(std::env::args().skip(1))?;
    let file = match &options.config {
        Some(file) => std::path::absolute(file)?,
        None => std::env::home_dir().ok_or("no home folder")?.join(".tweakterm").join("config.json"),
    };
    let config = config::Config::open(&file).map_err(|error| format!("{}: {error}", file.display()))?;
    for name in ["WT_SESSION", "WT_PROFILE_ID", "TERM_PROGRAM_VERSION"] {
        // SAFETY: no other thread has been started yet.
        unsafe { std::env::remove_var(name) };
    }
    let events = EventLoop::with_user_event().build()?;
    let mut app = app::App::new(options, config, events.create_proxy());
    events.run_app(&mut app)?;
    app.failure.map_or(Ok(()), |message| Err(message.into()))
}

fn main() {
    if let Err(error) = run() {
        win32::show_error(&error.to_string());
        std::process::exit(1);
    }
}
