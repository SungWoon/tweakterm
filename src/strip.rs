//! Where the tabs and buttons of the title bar are, in device pixels.
use winit::window::ResizeDirection;

use crate::settings::Part;

const HEIGHT: f64 = 32.0;
const TAB_WIDTH: f64 = 180.0;
const MIN_TAB_WIDTH: f64 = 48.0;
const TAB_CLOSE_WIDTH: f64 = 28.0;
const SMALL_BUTTON: f64 = 32.0;
const BUTTON: f64 = 46.0;
const DRAG_SPACE: f64 = 40.0;
const RESIZE_EDGE: f64 = 5.0;
const MENU_WIDTH: f64 = 200.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Tab(usize),
    TabClose(usize),
    NewTab,
    Menu,
    MenuItem(usize),
    Minimize,
    Maximize,
    Close,
    /// Empty title bar, or the top padding when the bar is hidden.
    Drag,
    Edge(ResizeDirection),
    SearchInput,
    SearchPrevious,
    SearchNext,
    SearchClose,
    Settings,
    /// Part of the settings screen.
    Panel(Part),
    Terminal,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }

    pub fn center(&self) -> f64 {
        self.x + self.width / 2.0
    }
}

pub struct Strip {
    pub scale: f64,
    pub width: f64,
    pub window_height: f64,
    pub tabs: usize,
    pub shown: bool,
    pub padding: f64,
    pub maximized: bool,
    /// Number of profiles in the open menu.
    pub menu: Option<usize>,
    pub searching: bool,
}

impl Strip {
    pub fn height(&self) -> f64 {
        if self.shown { (HEIGHT * self.scale).round() } else { 0.0 }
    }

    fn tab_width(&self) -> f64 {
        let taken = (3.0 * SMALL_BUTTON + 3.0 * BUTTON + DRAG_SPACE) * self.scale;
        let share = (self.width - taken) / self.tabs.max(1) as f64;
        share.clamp(MIN_TAB_WIDTH * self.scale, TAB_WIDTH * self.scale).floor()
    }

    pub fn tab(&self, index: usize) -> Rect {
        let width = self.tab_width();
        Rect { x: index as f64 * width, y: 0.0, width, height: self.height() }
    }

    /// The close button of a tab; tabs that are too narrow have none.
    pub fn tab_close(&self, index: usize) -> Option<Rect> {
        let tab = self.tab(index);
        let width = TAB_CLOSE_WIDTH * self.scale;
        (tab.width > 2.5 * width).then_some(Rect { x: tab.x + tab.width - width, width, ..tab })
    }

    pub fn button(&self, hit: Hit) -> Rect {
        let end = self.tabs as f64 * self.tab_width();
        let (small, large) = (SMALL_BUTTON * self.scale, BUTTON * self.scale);
        let (x, width) = match hit {
            Hit::NewTab => (end, small),
            Hit::Menu => (end + small, small),
            Hit::Settings => (self.width - 3.0 * large - small, small),
            Hit::Minimize => (self.width - 3.0 * large, large),
            Hit::Maximize => (self.width - 2.0 * large, large),
            _ => (self.width - large, large),
        };
        Rect { x, y: 0.0, width, height: self.height() }
    }

    pub fn menu_item(&self, index: usize) -> Rect {
        let height = (28.0 * self.scale).round();
        let width = MENU_WIDTH * self.scale;
        let x = self.button(Hit::Menu).x.min(self.width - width).max(0.0);
        Rect { x, y: self.height() + index as f64 * height, width, height }
    }

    /// The search bar, or one of the parts in it.
    pub fn search(&self, part: Option<Hit>) -> Rect {
        let scale = self.scale;
        let width = (380.0 * scale).min(self.width - 16.0 * scale).max(160.0 * scale);
        let bar =
            Rect { x: self.width - width - 8.0 * scale, y: self.height() + 8.0 * scale, width, height: 36.0 * scale };
        let button = 32.0 * scale;
        let end = bar.x + bar.width;
        match part {
            None => bar,
            Some(Hit::SearchPrevious) => Rect { x: end - 3.0 * button, width: button, ..bar },
            Some(Hit::SearchNext) => Rect { x: end - 2.0 * button, width: button, ..bar },
            Some(Hit::SearchClose) => Rect { x: end - button, width: button, ..bar },
            Some(_) => Rect { width: bar.width - 3.0 * button, ..bar },
        }
    }

    fn edge(&self, x: f64, y: f64) -> Option<ResizeDirection> {
        use ResizeDirection::*;
        if self.maximized {
            return None;
        }
        let edge = RESIZE_EDGE * self.scale;
        let (left, right) = (x < edge, x >= self.width - edge);
        match (y < edge, y >= self.window_height - edge) {
            (true, _) if left => Some(NorthWest),
            (true, _) if right => Some(NorthEast),
            (true, _) => Some(North),
            (_, true) if left => Some(SouthWest),
            (_, true) if right => Some(SouthEast),
            (_, true) => Some(South),
            _ if left => Some(West),
            _ if right => Some(East),
            _ => None,
        }
    }

    pub fn hit(&self, x: f64, y: f64) -> Hit {
        if let Some(index) = (0..self.menu.unwrap_or(0)).find(|index| self.menu_item(*index).contains(x, y)) {
            return Hit::MenuItem(index);
        }
        if let Some(direction) = self.edge(x, y) {
            return Hit::Edge(direction);
        }
        if self.searching && self.search(None).contains(x, y) {
            return [Hit::SearchPrevious, Hit::SearchNext, Hit::SearchClose]
                .into_iter()
                .find(|part| self.search(Some(*part)).contains(x, y))
                .unwrap_or(Hit::SearchInput);
        }
        if !self.shown {
            return if y < self.padding * self.scale { Hit::Drag } else { Hit::Terminal };
        }
        if y >= self.height() {
            return Hit::Terminal;
        }
        let buttons = [Hit::Close, Hit::Maximize, Hit::Minimize, Hit::Settings, Hit::NewTab, Hit::Menu];
        if let Some(hit) = buttons.into_iter().find(|hit| self.button(*hit).contains(x, y)) {
            return hit;
        }
        match (0..self.tabs).find(|index| self.tab(*index).contains(x, y)) {
            Some(index) if self.tab_close(index).is_some_and(|close| close.contains(x, y)) => Hit::TabClose(index),
            Some(index) => Hit::Tab(index),
            None => Hit::Drag,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(tabs: usize) -> Strip {
        Strip {
            scale: 1.0,
            width: 900.0,
            window_height: 600.0,
            tabs,
            shown: true,
            padding: 8.0,
            maximized: false,
            menu: None,
            searching: false,
        }
    }

    #[test]
    fn every_part_of_the_bar_can_be_hit() {
        let strip = strip(2);
        assert_eq!(strip.hit(20.0, 16.0), Hit::Tab(0));
        assert_eq!(strip.hit(350.0, 16.0), Hit::TabClose(1));
        assert_eq!(strip.hit(370.0, 16.0), Hit::NewTab);
        assert_eq!(strip.hit(400.0, 16.0), Hit::Menu);
        assert_eq!(strip.hit(600.0, 16.0), Hit::Drag);
        assert_eq!(strip.hit(880.0, 16.0), Hit::Close);
        assert_eq!(strip.hit(400.0, 300.0), Hit::Terminal);
        assert_eq!(strip.hit(899.0, 599.0), Hit::Edge(ResizeDirection::SouthEast));
    }

    #[test]
    fn many_tabs_shrink_and_leave_room_for_the_buttons() {
        let strip = strip(8);
        assert!(strip.button(Hit::Menu).x + 32.0 <= strip.button(Hit::Minimize).x);
        assert_eq!(strip.tab_close(0).is_some(), strip.tab(0).width > 70.0);
    }

    #[test]
    fn an_open_menu_covers_the_terminal() {
        let strip = Strip { menu: Some(2), ..strip(1) };
        let item = strip.menu_item(1);
        assert_eq!(strip.hit(item.center(), item.y + 1.0), Hit::MenuItem(1));
    }

    #[test]
    fn the_search_bar_lies_over_the_terminal() {
        let strip = Strip { searching: true, ..strip(1) };
        let bar = strip.search(None);
        assert_eq!(strip.hit(bar.x + 5.0, bar.y + 5.0), Hit::SearchInput);
        assert_eq!(strip.hit(bar.x + bar.width - 5.0, bar.y + 5.0), Hit::SearchClose);
        assert_eq!(strip.hit(bar.x - 5.0, bar.y + 5.0), Hit::Terminal);
    }

    #[test]
    fn without_a_bar_the_top_padding_moves_the_window() {
        let strip = Strip { shown: false, ..strip(1) };
        assert_eq!(strip.hit(300.0, 6.0), Hit::Drag);
        assert_eq!(strip.hit(300.0, 9.0), Hit::Terminal);
    }
}
