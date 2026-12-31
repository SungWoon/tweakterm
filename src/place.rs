//! Where on the screen a window goes.

/// Left, top, width and height in device pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// How far right and down the window is in the room around it: 0 is the left or top edge, 1 the other one.
pub type Spot = (f64, f64);

pub fn spot(action: &str) -> Option<Spot> {
    Some(match action {
        "windowTopLeft" => (0.0, 0.0),
        "windowTopRight" => (1.0, 0.0),
        "windowBottomLeft" => (0.0, 1.0),
        "windowBottomRight" => (1.0, 1.0),
        "windowCenter" => (0.5, 0.5),
        _ => return None,
    })
}

/// The place of a window, no larger than the screen.
pub fn place(screen: Area, (width, height): (i32, i32), (right, down): Spot) -> Area {
    let (width, height) = (width.min(screen.width), height.min(screen.height));
    let part = |room: i32, share: f64| (room as f64 * share).round() as i32;
    let (x, y) = (part(screen.width - width, right), part(screen.height - height, down));
    Area { x: screen.x + x, y: screen.y + y, width, height }
}

pub fn spot_of(window: Area, screen: Area) -> Spot {
    let share = |start: i32, room: i32| if room > 0 { (start as f64 / room as f64).clamp(0.0, 1.0) } else { 0.0 };
    (share(window.x - screen.x, screen.width - window.width), share(window.y - screen.y, screen.height - window.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = Area { x: -1000, y: 40, width: 1000, height: 760 };

    #[test]
    fn a_window_keeps_its_size_and_touches_the_corner() {
        let at = |action| place(SCREEN, (400, 300), spot(action).unwrap());
        assert_eq!(at("windowTopLeft"), Area { x: -1000, y: 40, width: 400, height: 300 });
        assert_eq!(at("windowBottomRight"), Area { x: -400, y: 500, width: 400, height: 300 });
        assert_eq!(at("windowCenter"), Area { x: -700, y: 270, width: 400, height: 300 });
        assert_eq!(place(SCREEN, (3000, 300), (1.0, 0.0)), Area { x: -1000, y: 40, width: 1000, height: 300 });
    }

    #[test]
    fn a_window_goes_to_the_same_spot_of_another_screen() {
        let other = Area { x: 0, y: 0, width: 2000, height: 1000 };
        for action in ["windowTopRight", "windowBottomLeft", "windowCenter"] {
            let here = place(SCREEN, (400, 300), spot(action).unwrap());
            let there = place(other, (400, 300), spot_of(here, SCREEN));
            assert_eq!(there, place(other, (400, 300), spot(action).unwrap()));
        }
        assert_eq!(spot_of(other, other), (0.0, 0.0));
    }
}
