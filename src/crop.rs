//! Which rows of the program's screen are shown. The program gets a taller screen than the window
//! has room for, and the extra rows at the top and bottom are never drawn.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rows {
    pub visible: usize,
    pub total: usize,
}

pub fn measure_rows(available: usize, cell: usize, hide_top: usize, hide_bottom: usize) -> Rows {
    let visible = (available / cell.max(1)).max(1);
    Rows { visible, total: visible + hide_top + hide_bottom }
}

pub fn first_visible_row(hide_top: usize, cursor_row: Option<usize>, at_oldest: bool) -> usize {
    if at_oldest { 0 } else { cursor_row.map_or(hide_top, |row| row.min(hide_top)) }
}

/// Hides fewer rows at the bottom rather than hiding the cursor, so the top edge never has to move.
pub fn bottom_below_cursor(hide_bottom: usize, rows: usize, cursor_row: usize) -> usize {
    hide_bottom.min(rows.saturating_sub(1 + cursor_row))
}

/// More rows than this below an input box are something to read, such as a list of shortcuts.
const STATUS_ROWS: usize = 6;

/// Whether a row is the line that closes an input box. Programs draw small things over its right end.
pub fn is_border(text: &str) -> bool {
    let text = text.trim();
    let line = text.chars().take_while(|c| "─━═╰╯└┘┗┛╚╝".contains(*c)).count();
    line >= 10 && line * 2 >= text.chars().count()
}

/// Rows to hide at the bottom without being told how many: the first border below the cursor and
/// what is under it. None means that the screen does not show where to cut.
pub fn rows_below_input(rows: usize, border: Option<usize>, cursor_shown: bool, keep: usize) -> Option<usize> {
    // Programs hide the cursor while a menu is open, and menus must be seen as a whole.
    if !cursor_shown {
        return Some(0);
    }
    let below = rows.saturating_sub(border?);
    Some(if below > STATUS_ROWS { 0 } else { below.saturating_sub(keep) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_rows_are_added_on_top_of_the_rows_that_fit() {
        assert_eq!(measure_rows(370, 10, 1, 2), Rows { visible: 37, total: 40 });
        assert_eq!(measure_rows(3, 10, 0, 0).visible, 1);
    }

    #[test]
    fn the_top_edge_hides_its_rows_unless_the_cursor_is_in_them() {
        assert_eq!(first_visible_row(5, None, false), 5);
        assert_eq!(first_visible_row(5, Some(39), false), 5);
        assert_eq!(first_visible_row(5, Some(2), false), 2);
        assert_eq!(first_visible_row(5, None, true), 0);
    }

    #[test]
    fn the_bottom_edge_stops_right_below_the_cursor() {
        assert_eq!(bottom_below_cursor(2, 42, 38), 2);
        assert_eq!(bottom_below_cursor(6, 45, 41), 3);
        assert_eq!(bottom_below_cursor(3, 42, 41), 0);
    }

    #[test]
    fn borders_are_told_from_text() {
        assert!(is_border(&"─".repeat(80)) && is_border(&format!("  ╰{}╯ ", "─".repeat(20))));
        assert!(is_border(&format!("{}   .· ω ·.  ", "─".repeat(80))));
        assert!(!is_border(&format!("{} a table with a long text", "─".repeat(12))));
        assert!(!is_border("") && !is_border("───") && !is_border("──────── title ────────"));
    }

    #[test]
    fn rows_below_an_input_box_are_hidden_unless_they_are_worth_reading() {
        assert_eq!(rows_below_input(34, Some(31), true, 0), Some(3));
        assert_eq!(rows_below_input(34, Some(31), true, 1), Some(2));
        assert_eq!(rows_below_input(34, Some(31), true, 9), Some(0));
        assert_eq!(rows_below_input(34, Some(26), true, 0), Some(0));
        assert_eq!(rows_below_input(34, Some(31), false, 0), Some(0));
        assert_eq!(rows_below_input(34, None, true, 0), None);
    }
}
