//! Passes window and terminal events on to the view.
use std::time::Duration;

use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::WindowId;

use crate::config::Config;
use crate::options::Options;
use crate::tab::AppEvent;
use crate::view::View;

const CONFIG_CHECK: Duration = Duration::from_millis(500);

pub struct App {
    start: Option<(Options, Config)>,
    proxy: EventLoopProxy<AppEvent>,
    view: Option<View>,
    pub failure: Option<String>,
}

impl App {
    pub fn new(options: Options, config: Config, proxy: EventLoopProxy<AppEvent>) -> Self {
        Self { start: Some((options, config)), proxy, view: None, failure: None }
    }

    fn settle(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.as_ref().is_some_and(|view| view.done) {
            event_loop.exit();
        }
    }
}

/// Editors often replace the file instead of writing to it, so its time is checked instead of the file watched.
fn watch_config(config: &Config, proxy: EventLoopProxy<AppEvent>) {
    let file = config.file.clone();
    let stamp = move || std::fs::metadata(&file).and_then(|data| Ok((data.modified()?, data.len()))).ok();
    std::thread::spawn(move || {
        let mut last = stamp();
        loop {
            std::thread::sleep(CONFIG_CHECK);
            let now = stamp();
            if now != last {
                last = now;
                if proxy.send_event(AppEvent::ConfigChanged).is_err() {
                    return;
                }
            }
        }
    });
}

impl ApplicationHandler<AppEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Some((options, config)) = self.start.take() else { return };
        watch_config(&config, self.proxy.clone());
        match View::open(event_loop, options, config, self.proxy.clone()) {
            Ok(view) => self.view = Some(view),
            Err(error) => {
                self.failure = Some(error.to_string());
                event_loop.exit();
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {
        if let Some(view) = &mut self.view {
            view.run_timers();
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let next = self.view.as_ref().and_then(View::next_timer);
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        let Some(view) = &mut self.view else { return };
        match event {
            AppEvent::Terminal(id, event) => view.terminal_event(id, event),
            AppEvent::ConfigChanged => view.reload_config(),
            AppEvent::Picked(path, value) => view.save(&path, Some(value)),
        }
        self.settle(event_loop);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else { return };
        if let Err(error) = view.window_event(event) {
            self.failure = Some(format!("could not draw: {error}"));
            event_loop.exit();
        }
        self.settle(event_loop);
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(view) = self.view.take() {
            view.close();
        }
    }
}
