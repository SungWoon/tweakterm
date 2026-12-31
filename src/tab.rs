//! One tab: a session with its settings and the rows of it that are shown.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::{Config, TermMode};
use alacritty_terminal::vte::ansi::{CursorShape, CursorStyle};
use serde_json::Value;
use winit::event_loop::EventLoopProxy;

use crate::config::{self, KeyPath, Settings};
use crate::crop::{bottom_below_cursor, first_visible_row, is_border, rows_below_input};
use crate::session::{Session, Size};
use crate::tabs::SavedTab;
use crate::theme::Theme;
use crate::title::{TitleActivity, folder_from_prompt, is_executable_path, plain_title};

const SETTLE: Duration = Duration::from_millis(150);

#[derive(Debug)]
pub enum AppEvent {
    Terminal(u64, Event),
    ConfigChanged,
    /// A file or color was chosen for a setting.
    Picked(KeyPath, Value),
}

#[derive(Clone)]
pub struct Listener {
    id: u64,
    proxy: EventLoopProxy<AppEvent>,
}

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        // Fails only while the app is closing.
        let _ = self.proxy.send_event(AppEvent::Terminal(self.id, event));
    }
}

pub struct Tab {
    pub id: u64,
    pub settings: Settings,
    pub theme: Theme,
    pub session: Session<Listener>,
    pub exited: bool,
    /// Rows of the terminal that fit in the window.
    pub visible: usize,
    pub settle_at: Option<Instant>,
    /// Something happened here while the tab was not being looked at.
    pub needs_attention: bool,
    activity: TitleActivity,
    cwd: String,
    program_title: String,
    custom_title: String,
    hiding: bool,
    /// Rows hidden at the bottom right now; fewer than asked for while the cursor is in them.
    bottom: usize,
    /// Rows by which the view is moved down to show the bottom without resizing the program.
    shift: usize,
    revealed_row: Option<usize>,
    cursor_state: Option<CursorState>,
}

#[derive(Clone, Copy, PartialEq)]
struct CursorState {
    rows: usize,
    line: i32,
    offset: usize,
    shown: bool,
    full_screen: bool,
    /// The first border below the cursor, looked for only when rows are hidden automatically.
    border: Option<usize>,
}

fn terminal_config(settings: &Settings) -> Config {
    let appearance = &settings.appearance;
    let shape = match appearance.cursor_style {
        config::CursorStyle::Bar => CursorShape::Beam,
        config::CursorStyle::Block => CursorShape::Block,
        config::CursorStyle::Underline => CursorShape::Underline,
    };
    Config {
        scrolling_history: appearance.scrollback as usize,
        default_cursor_style: CursorStyle { shape, blinking: appearance.cursor_blink },
        ..Config::default()
    }
}

impl Tab {
    pub fn open(
        id: u64,
        saved: SavedTab,
        settings: Settings,
        size: Size,
        cell: (usize, usize),
        proxy: EventLoopProxy<AppEvent>,
    ) -> Self {
        let cwd = if settings.launch.cwd.is_empty() { saved.cwd } else { settings.launch.cwd.clone() };
        let folder = Some(PathBuf::from(&cwd)).filter(|folder| folder.is_dir()).or_else(std::env::home_dir);
        let listener = Listener { id, proxy };
        let session = Session::start(&settings.launch, folder, terminal_config(&settings), size, cell, listener);
        Self {
            id,
            theme: Theme::new(&settings.colors),
            session,
            exited: false,
            visible: size.rows,
            settle_at: None,
            needs_attention: false,
            activity: TitleActivity::default(),
            cwd,
            program_title: settings.profile.clone(),
            custom_title: saved.name,
            hiding: true,
            bottom: settings.appearance.hide_bottom,
            shift: 0,
            revealed_row: None,
            cursor_state: None,
            settings,
        }
    }

    pub fn apply(&mut self, settings: Settings) {
        self.theme = Theme::new(&settings.colors);
        self.session.term.lock().set_options(terminal_config(&settings));
        self.settings = settings;
        self.reset_crop();
    }

    pub fn title(&self) -> String {
        [&self.custom_title, &self.program_title]
            .into_iter()
            .map(|title| plain_title(title))
            .find(|title| !title.is_empty())
            .unwrap_or_else(|| self.settings.profile.clone())
    }

    /// An empty name goes back to the title set by the program.
    pub fn rename(&mut self, name: &str) {
        self.custom_title = name.trim().into();
    }

    /// Returns whether the program has just stopped working, as far as its title tells.
    pub fn set_program_title(&mut self, title: Option<String>) -> bool {
        let stopped = self.activity.stopped(title.as_deref().unwrap_or_default());
        let title = title.filter(|title| !title.is_empty() && !is_executable_path(title));
        self.program_title = title.unwrap_or_else(|| self.settings.profile.clone());
        stopped
    }

    /// What it takes to open this tab again.
    pub fn saved(&mut self) -> SavedTab {
        // Full-screen programs hide the prompt, so the last known folder is kept.
        let line = self.session.term.lock().grid().cursor.point.line;
        if let Some(folder) = self.folder_at(line) {
            self.cwd = folder;
        }
        SavedTab { profile: self.settings.profile.clone(), name: self.custom_title.clone(), cwd: self.cwd.clone() }
    }

    /// The last known folder, for names that no prompt gives a folder for.
    pub fn cwd(&self) -> &str {
        &self.cwd
    }

    /// The folder of the prompt above a line, or of the one below when the screen was cleared in between.
    pub fn folder_at(&self, line: Line) -> Option<String> {
        let term = self.session.term.lock();
        if term.mode().contains(TermMode::ALT_SCREEN) {
            return None;
        }
        let last = Column(term.columns() - 1);
        let above = (term.topmost_line().0..=line.0).rev();
        above.chain(line.0 + 1..=term.bottommost_line().0).find_map(|row| {
            // Skip most rows without copying their text: a prompt starts with "(", "P" or a drive.
            let line = Line(row);
            let start = term.grid()[line][Column(0)].c;
            if start != '(' && !start.is_ascii_alphabetic() {
                return None;
            }
            let text = term.bounds_to_string(Point::new(line, Column(0)), Point::new(line, last));
            folder_from_prompt(&text).filter(|folder| Path::new(folder).is_dir()).map(Into::into)
        })
    }

    pub fn hidden(&self) -> (usize, usize) {
        let appearance = &self.settings.appearance;
        if self.hiding { (appearance.hide_top, appearance.hide_bottom) } else { (0, 0) }
    }

    /// Rows to add at the top and bottom of the ones that fit in the window.
    pub fn extra_rows(&self) -> (usize, usize) {
        (self.hidden().0, self.bottom)
    }

    pub fn toggle_hiding(&mut self) {
        self.hiding = !self.hiding;
        self.reset_crop();
    }

    fn reset_crop(&mut self) {
        self.bottom = self.hidden().1;
        self.shift = 0;
        self.revealed_row = None;
        self.cursor_state = None;
        self.watch_cursor();
    }

    /// Programs move the cursor around while repainting; only react once it has stayed in place.
    pub fn watch_cursor(&mut self) {
        let term = self.session.term.lock();
        let (rows, line) = (term.screen_lines(), term.grid().cursor.point.line.0);
        let last = Column(term.columns() - 1);
        let is_border = |row: &i32| {
            is_border(&term.bounds_to_string(Point::new(Line(*row), Column(0)), Point::new(Line(*row), last)))
        };
        let automatic = self.hiding && self.settings.appearance.auto_hide;
        let border = if automatic { (line + 1..rows as i32).find(is_border) } else { None };
        let state = CursorState {
            rows,
            line,
            offset: term.grid().display_offset(),
            shown: term.mode().contains(TermMode::SHOW_CURSOR),
            full_screen: term.mode().contains(TermMode::ALT_SCREEN),
            border: border.map(|row| row as usize),
        };
        drop(term);
        if self.cursor_state != Some(state) {
            self.cursor_state = Some(state);
            self.settle_at = Some(Instant::now() + SETTLE);
        }
    }

    pub fn keep_cursor_visible(&mut self) {
        self.settle_at = None;
        let Some(state) = self.cursor_state else { return };
        let appearance = &self.settings.appearance;
        let follow = appearance.reveal_cursor && state.shown && state.offset == 0;
        self.revealed_row = follow.then_some(state.line.max(0) as usize);
        if self.hiding && appearance.auto_hide && state.offset == 0 {
            self.shift = 0;
            match rows_below_input(state.rows, state.border, state.shown, appearance.auto_hide_keep) {
                // The program keeps its size, so that opening a menu does not make it repaint twice.
                Some(0) if state.full_screen => self.shift = self.bottom,
                Some(rows) => self.bottom = rows,
                None => self.bottom = self.hidden().1,
            }
            if state.border.is_some() || !state.shown {
                return;
            }
        }
        if let Some(row) = self.revealed_row {
            self.bottom = bottom_below_cursor(self.hidden().1, state.rows, row);
        }
    }

    /// First row of the terminal screen that is drawn.
    pub fn first_row(&self) -> usize {
        let term = self.session.term.lock();
        let (offset, history) = (term.grid().display_offset(), term.history_size());
        let revealed = if offset == 0 { self.revealed_row } else { None };
        first_visible_row(self.hidden().0 + self.shift, revealed, history > 0 && offset == history)
    }

    pub fn has_selection(&self) -> bool {
        self.session.term.lock().selection.as_ref().is_some_and(|selection| !selection.is_empty())
    }
}
