// No console window next to the terminal, but keep one in debug builds for messages.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod canvas;
mod config;
mod crop;
mod draw;
mod draw_settings;
mod font;
mod input;
mod keys;
mod language;
mod lines;
mod links;
mod options;
mod picture;
mod place;
mod session;
mod settings;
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
    if let Some(register) = options.register {
        // Without a config the language follows Windows. Registering does not create one.
        let config = file.exists().then(|| config::Config::open(&file)).transpose()?;
        language::choose(config.as_ref().map_or("auto", |config| config.language()));
        let registration = win32::Registration::of_user()?;
        let done = if register { registration.add() } else { registration.remove() }?;
        win32::show_message(&done, false);
        return Ok(());
    }
    let config = config::Config::open(&file).map_err(|error| format!("{}: {error}", file.display()))?;
    language::choose(config.language());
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
        win32::show_message(&error.to_string(), true);
        std::process::exit(1);
    }
}
