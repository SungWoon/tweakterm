// No console window next to the terminal, but keep one in debug builds for messages.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod canvas;
mod crop;
mod font;
mod keys;
mod options;
mod session;
mod theme;

use winit::event_loop::EventLoop;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = options::parse(std::env::args().skip(1))?;
    for name in ["WT_SESSION", "WT_PROFILE_ID", "TERM_PROGRAM_VERSION"] {
        // SAFETY: no other thread has been started yet.
        unsafe { std::env::remove_var(name) };
    }
    let events = EventLoop::with_user_event().build()?;
    let mut app = app::App::new(options, events.create_proxy());
    events.run_app(&mut app)?;
    app.failure.map_or(Ok(()), |message| Err(message.into()))
}
