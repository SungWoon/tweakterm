//! Text of the terminal grid with the cell of every character, joined over wrapped rows.
use alacritty_terminal::Term;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::cell::Flags;

pub struct LogicalLine {
    pub text: Vec<char>,
    pub cells: Vec<Point>,
    /// The rows it covers.
    pub first: Line,
    pub last: Line,
}

fn wraps<T>(term: &Term<T>, line: Line) -> bool {
    term.grid()[line][Column(term.columns() - 1)].flags.contains(Flags::WRAPLINE)
}

pub fn logical_line<T>(term: &Term<T>, row: Line) -> LogicalLine {
    let (mut first, mut last) = (row, row);
    while first > term.topmost_line() && wraps(term, first - 1) {
        first -= 1;
    }
    while last < term.bottommost_line() && wraps(term, last) {
        last += 1;
    }
    let mut line = LogicalLine { text: Vec::new(), cells: Vec::new(), first, last };
    for row in first.0..=last.0 {
        for (column, cell) in term.grid()[Line(row)].into_iter().enumerate() {
            if !cell.flags.intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER) {
                line.text.push(cell.c);
                line.cells.push(Point::new(Line(row), Column(column)));
            }
        }
    }
    let used = line.text.iter().rposition(|character| *character != ' ').map_or(0, |at| at + 1);
    line.text.truncate(used);
    line.cells.truncate(used);
    line
}

/// Every place the text occurs, ignoring case, from the oldest output to the newest.
pub fn search<T>(term: &Term<T>, wanted: &str) -> Vec<(Point, Point)> {
    let lower = |character: char| character.to_lowercase().next().unwrap_or(character);
    let wanted: Vec<char> = wanted.chars().map(lower).collect();
    let mut found = Vec::new();
    let mut row = term.topmost_line();
    while !wanted.is_empty() && row <= term.bottommost_line() {
        let line = logical_line(term, row);
        row = line.last + 1;
        let text: Vec<char> = line.text.iter().copied().map(lower).collect();
        let mut at = 0;
        while at + wanted.len() <= text.len() {
            if text[at..].starts_with(&wanted) {
                found.push((line.cells[at], line.cells[at + wanted.len() - 1]));
                at += wanted.len();
            } else {
                at += 1;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Size;
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::term::Config;
    use alacritty_terminal::vte::ansi::{Processor, StdSyncHandler};

    #[test]
    fn text_is_found_across_wrapped_rows_and_history() {
        let mut term = Term::new(Config::default(), &Size { cols: 6, rows: 2 }, VoidListener);
        Processor::<StdSyncHandler>::new().advance(&mut term, "Needle\r\na한글NEEDle\r\n\r\nend".as_bytes());
        let found = search(&term, "needle");
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].0.column, Column(0));
        assert_eq!((found[1].0.column, found[1].1.column), (Column(5), Column(4)));
        assert_eq!(found[1].1.line, found[1].0.line + 1);
        assert_eq!(logical_line(&term, found[1].1.line).text.iter().collect::<String>(), "a한글NEEDle");
        assert_eq!(search(&term, ""), []);
    }
}
