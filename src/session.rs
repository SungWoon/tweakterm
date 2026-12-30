//! One shell in a pseudo console, with the terminal state it draws into.
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;

use alacritty_terminal::Term;
use alacritty_terminal::event::{EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Config;
use alacritty_terminal::tty::{self, Options, Shell};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub cols: usize,
    pub rows: usize,
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.rows
    }

    fn screen_lines(&self) -> usize {
        self.rows
    }

    fn columns(&self) -> usize {
        self.cols
    }
}

pub struct Session<L: EventListener + Clone + Send + 'static> {
    pub term: Arc<FairMutex<Term<L>>>,
    sender: EventLoopSender,
    thread: Option<JoinHandle<()>>,
    size: Size,
}

/// A process may be told to ignore Ctrl+C, and programs started from it inherit that. Undo it, or
/// Ctrl+C would not stop anything when the terminal itself was started that way.
fn accept_ctrl_c() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: *const std::ffi::c_void, add: i32) -> i32;
    }
    // SAFETY: a null handler only changes the inherited flag of this process.
    unsafe { SetConsoleCtrlHandler(std::ptr::null(), 0) };
}

fn window_size(size: Size, cell: (usize, usize)) -> WindowSize {
    WindowSize {
        num_lines: size.rows as u16,
        num_cols: size.cols as u16,
        cell_width: cell.0 as u16,
        cell_height: cell.1 as u16,
    }
}

impl<L: EventListener + Clone + Send + 'static> Session<L> {
    pub fn start(
        command: &[String],
        cwd: Option<PathBuf>,
        size: Size,
        cell: (usize, usize),
        listener: L,
    ) -> std::io::Result<Self> {
        let env = [("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("TERM_PROGRAM", "tweakterm")];
        let options = Options {
            shell: command.split_first().map(|(program, args)| Shell::new(program.clone(), args.to_vec())),
            working_directory: cwd,
            drain_on_exit: true,
            env: HashMap::from(env.map(|(name, value)| (name.into(), value.into()))),
            escape_args: true,
        };
        accept_ctrl_c();
        let pty = tty::new(&options, window_size(size, cell), 0)?;
        let term = Arc::new(FairMutex::new(Term::new(Config::default(), &size, listener.clone())));
        let events = EventLoop::new(term.clone(), listener, pty, true, false)?;
        let sender = events.channel();
        let thread = std::thread::spawn(move || drop(events.spawn().join()));
        Ok(Self { term, sender, thread: Some(thread), size })
    }

    pub fn write(&self, bytes: impl Into<Cow<'static, [u8]>>) {
        let bytes = bytes.into();
        if !bytes.is_empty() {
            // Fails only once the shell is gone.
            let _ = self.sender.send(Msg::Input(bytes));
        }
    }

    pub fn resize(&mut self, size: Size, cell: (usize, usize)) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.term.lock().resize(size);
        let _ = self.sender.send(Msg::Resize(window_size(size, cell)));
    }

    pub fn size(&self) -> Size {
        self.size
    }
}

impl<L: EventListener + Clone + Send + 'static> Drop for Session<L> {
    // Closing the pseudo console ends the programs in it, so wait for that before the process exits.
    fn drop(&mut self) {
        let _ = self.sender.send(Msg::Shutdown);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::event::Event;
    use alacritty_terminal::index::{Column, Line, Point};
    use std::sync::Mutex;
    use std::sync::mpsc::{Sender, channel};
    use std::time::{Duration, Instant};

    #[derive(Clone)]
    struct Replies(Arc<Mutex<Sender<String>>>);

    impl EventListener for Replies {
        fn send_event(&self, event: Event) {
            if let Event::PtyWrite(text) = event {
                let _ = self.0.lock().unwrap().send(text);
            }
        }
    }

    #[test]
    fn a_shell_shows_hangul_and_ctrl_c_stops_a_program() {
        let (sender, replies) = channel();
        let command = ["cmd.exe", "/q", "/k", "chcp 65001 >nul"].map(String::from);
        let size = Size { cols: 80, rows: 24 };
        let session = Session::start(&command, None, size, (8, 16), Replies(Arc::new(Mutex::new(sender)))).unwrap();
        let screen = || {
            let term = session.term.lock();
            term.bounds_to_string(Point::new(Line(0), Column(0)), Point::new(Line(23), Column(79)))
        };
        let wait_for = |what: &str, found: &dyn Fn(&str) -> bool| {
            let deadline = Instant::now() + Duration::from_secs(10);
            while !found(&screen()) {
                while let Ok(reply) = replies.try_recv() {
                    session.write(reply.into_bytes());
                }
                assert!(Instant::now() < deadline, "no {what} in:\n{}", screen());
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait_for("prompt", &|text| text.contains('>'));
        session.write("echo 한글-%TERM_PROGRAM%\r".as_bytes());
        wait_for("hangul", &|text| text.contains("한글-tweakterm"));
        session.write("ping -t 127.0.0.1\r".as_bytes());
        wait_for("ping", &|text| text.contains("127.0.0.1:"));
        session.write(vec![3]);
        wait_for("stop", &|text| text.contains("^C") || text.contains("Control-C"));
        session.write("echo done-%OS%\r".as_bytes());
        wait_for("next command", &|text| text.contains("done-Windows_NT"));
    }
}
