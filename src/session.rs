//! One shell in a pseudo console, with the terminal state it draws into.
use std::borrow::Cow;
use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;

use alacritty_terminal::Term;
use alacritty_terminal::event::{Event, EventListener, OnResize, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Config;
use alacritty_terminal::tty::{self, ChildEvent, EventedPty, EventedReadWrite, Options, Shell};
use alacritty_terminal::vte::ansi::Processor;
use polling::{Event as PollEvent, PollMode, Poller};

use crate::config::Launch;
use crate::title::NotificationScanner;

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
    /// Missing when the program could not be started.
    shell: Option<(EventLoopSender, JoinHandle<()>)>,
    size: Size,
}

/// Output of a program on its way to the terminal. A notification in it is passed on as a bell.
struct Output<L> {
    pty: tty::Pty,
    scanner: NotificationScanner,
    listener: L,
}

impl<L> Output<L> {
    fn new(pty: tty::Pty, listener: L) -> Self {
        Self { pty, scanner: NotificationScanner::default(), listener }
    }
}

impl<L: EventListener> io::Read for Output<L> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = self.pty.reader().read(buffer)?;
        if self.scanner.scan(&buffer[..count]) {
            self.listener.send_event(Event::Bell);
        }
        Ok(count)
    }
}

struct Watched<L>(Output<L>);

impl<L: EventListener> EventedReadWrite for Watched<L> {
    type Reader = Output<L>;
    type Writer = <tty::Pty as EventedReadWrite>::Writer;

    unsafe fn register(&mut self, poll: &Arc<Poller>, event: PollEvent, mode: PollMode) -> io::Result<()> {
        // SAFETY: the caller keeps to the same contract.
        unsafe { self.0.pty.register(poll, event, mode) }
    }

    fn reregister(&mut self, poll: &Arc<Poller>, event: PollEvent, mode: PollMode) -> io::Result<()> {
        self.0.pty.reregister(poll, event, mode)
    }

    fn deregister(&mut self, poll: &Arc<Poller>) -> io::Result<()> {
        self.0.pty.deregister(poll)
    }

    fn reader(&mut self) -> &mut Self::Reader {
        &mut self.0
    }

    fn writer(&mut self) -> &mut Self::Writer {
        self.0.pty.writer()
    }
}

impl<L: EventListener> EventedPty for Watched<L> {
    fn next_child_event(&mut self) -> Option<ChildEvent> {
        self.0.pty.next_child_event()
    }
}

impl<L> OnResize for Watched<L> {
    fn on_resize(&mut self, size: WindowSize) {
        self.0.pty.on_resize(size);
    }
}

/// A process may be told to ignore Ctrl+C, and programs started from it inherit that. Undo it, or
/// Ctrl+C would not stop anything when the terminal itself was started that way.
fn accept_ctrl_c() {
    // SAFETY: a null handler only changes the inherited flag of this process.
    unsafe { windows_sys::Win32::System::Console::SetConsoleCtrlHandler(None, 0) };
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
    /// A program that cannot be started leaves a session that shows why.
    pub fn start(
        launch: &Launch,
        cwd: Option<PathBuf>,
        config: Config,
        size: Size,
        cell: (usize, usize),
        listener: L,
    ) -> Self {
        let term = Arc::new(FairMutex::new(Term::new(config, &size, listener.clone())));
        let mut session = Self { term, shell: None, size };
        match session.spawn(launch, cwd, cell, listener) {
            Ok(shell) => session.shell = Some(shell),
            Err(error) => session.print_failure(&format!("could not start {}: {error}", launch.command)),
        }
        session
    }

    fn spawn(
        &self,
        launch: &Launch,
        cwd: Option<PathBuf>,
        cell: (usize, usize),
        listener: L,
    ) -> std::io::Result<(EventLoopSender, JoinHandle<()>)> {
        let own = [("TERM", "xterm-256color"), ("COLORTERM", "truecolor"), ("TERM_PROGRAM", "tweakterm")];
        let mut env = HashMap::from(own.map(|(name, value)| (name.into(), value.into())));
        env.extend(launch.env.clone());
        let options = Options {
            shell: Some(Shell::new(launch.command.clone(), launch.args.clone())),
            working_directory: cwd,
            drain_on_exit: true,
            env,
            escape_args: true,
        };
        accept_ctrl_c();
        let pty = tty::new(&options, window_size(self.size, cell), 0)?;
        let events =
            EventLoop::new(self.term.clone(), listener.clone(), Watched(Output::new(pty, listener)), true, false)?;
        let sender = events.channel();
        Ok((sender, std::thread::spawn(move || drop(events.spawn().join()))))
    }

    pub fn print_failure(&self, message: &str) {
        let text = format!("\x1b[?25h\x1b[0m\r\n\x1b[31m[{message}]\x1b[0m\r\n");
        Processor::<alacritty_terminal::vte::ansi::StdSyncHandler>::new()
            .advance(&mut *self.term.lock(), text.as_bytes());
    }

    fn tell(&self, message: Msg) {
        if let Some((sender, _)) = &self.shell {
            // Fails only once the program is gone.
            let _ = sender.send(message);
        }
    }

    pub fn write(&self, bytes: impl Into<Cow<'static, [u8]>>) {
        let bytes = bytes.into();
        if !bytes.is_empty() {
            self.tell(Msg::Input(bytes));
        }
    }

    pub fn resize(&mut self, size: Size, cell: (usize, usize)) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.term.lock().resize(size);
        self.tell(Msg::Resize(window_size(size, cell)));
    }

    pub fn size(&self) -> Size {
        self.size
    }
}

impl<L: EventListener + Clone + Send + 'static> Drop for Session<L> {
    // Closing the pseudo console ends the programs in it, so wait for that before the process exits.
    fn drop(&mut self) {
        self.tell(Msg::Shutdown);
        if let Some((_, thread)) = self.shell.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::index::{Column, Line, Point};
    use std::sync::Mutex;
    use std::sync::mpsc::{Sender, channel};
    use std::time::{Duration, Instant};

    #[derive(Clone)]
    struct Silent;

    impl EventListener for Silent {}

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
        let launch = Launch {
            command: "cmd.exe".into(),
            args: ["/q", "/k", "chcp 65001 >nul"].map(String::from).into(),
            cwd: String::new(),
            env: HashMap::from([("FROM_PROFILE".into(), "yes".into())]),
        };
        let size = Size { cols: 80, rows: 24 };
        let listener = Replies(Arc::new(Mutex::new(sender)));
        let session = Session::start(&launch, None, Config::default(), size, (8, 16), listener);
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
        session.write("echo 한글-%TERM_PROGRAM%-%FROM_PROFILE%\r".as_bytes());
        wait_for("hangul", &|text| text.contains("한글-tweakterm-yes"));
        session.write("ping -t 127.0.0.1\r".as_bytes());
        wait_for("ping", &|text| text.contains("127.0.0.1:"));
        session.write(vec![3]);
        wait_for("stop", &|text| text.contains("^C") || text.contains("Control-C"));
        session.write("echo done-%OS%\r".as_bytes());
        wait_for("next command", &|text| text.contains("done-Windows_NT"));
    }

    #[test]
    fn a_missing_program_is_reported_in_the_terminal() {
        let launch =
            Launch { command: "no-such-program.exe".into(), args: vec![], cwd: String::new(), env: HashMap::new() };
        let size = Size { cols: 80, rows: 5 };
        let session = Session::start(&launch, None, Config::default(), size, (8, 16), Silent);
        let text =
            session.term.lock().bounds_to_string(Point::new(Line(0), Column(0)), Point::new(Line(4), Column(79)));
        assert!(text.contains("could not start no-such-program.exe"), "{text}");
    }
}
