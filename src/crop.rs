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
}
