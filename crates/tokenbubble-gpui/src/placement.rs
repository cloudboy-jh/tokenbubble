//! Where to open the popup relative to the tray icon, in physical screen pixels.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    Bottom,
    Top,
    Left,
    Right,
}

/// Fit the popup inside the work area next to the tray icon. With an auto-hidden
/// taskbar, use the anchor's nearest edge.
pub fn popup_bounds(
    anchor: (i32, i32),
    monitor: Rect,
    work: Rect,
    (width, height): (i32, i32),
    margin: i32,
) -> Rect {
    let available_width = work.right - work.left;
    let available_height = work.bottom - work.top;
    let margin = margin.min((available_width.min(available_height) - 1) / 2);
    let width = width.min(available_width - 2 * margin);
    let height = height.min(available_height - 2 * margin);
    let edge = if work.bottom < monitor.bottom {
        Edge::Bottom
    } else if work.top > monitor.top {
        Edge::Top
    } else if work.left > monitor.left {
        Edge::Left
    } else if work.right < monitor.right {
        Edge::Right
    } else {
        let distances = [
            (monitor.bottom - anchor.1, Edge::Bottom),
            (anchor.1 - monitor.top, Edge::Top),
            (anchor.0 - monitor.left, Edge::Left),
            (monitor.right - anchor.0, Edge::Right),
        ];
        distances
            .into_iter()
            .min_by_key(|(distance, _)| *distance)
            .map(|(_, edge)| edge)
            .unwrap_or(Edge::Bottom)
    };
    let (x, y) = match edge {
        Edge::Bottom => (anchor.0 - width / 2, work.bottom - height - margin),
        Edge::Top => (anchor.0 - width / 2, work.top + margin),
        Edge::Left => (work.left + margin, anchor.1 - height / 2),
        Edge::Right => (work.right - width - margin, anchor.1 - height / 2),
    };
    let left = x.clamp(work.left + margin, work.right - width - margin);
    let top = y.clamp(work.top + margin, work.bottom - height - margin);
    Rect {
        left,
        top,
        right: left + width,
        bottom: top + height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: Rect = Rect {
        left: 0,
        top: 0,
        right: 2560,
        bottom: 1440,
    };

    fn work(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn bottom_taskbar_opens_above_the_icon_and_stays_on_screen() {
        let work = work(0, 0, 2560, 1392);
        assert_eq!(
            popup_bounds((2000, 1416), MONITOR, work, (510, 600), 12),
            Rect {
                left: 1745,
                top: 780,
                right: 2255,
                bottom: 1380
            }
        );
        // An icon at the far right edge pushes the popup inward.
        assert_eq!(
            popup_bounds((2550, 1416), MONITOR, work, (510, 600), 12),
            Rect {
                left: 2038,
                top: 780,
                right: 2548,
                bottom: 1380
            }
        );
    }

    #[test]
    fn other_taskbar_edges_open_beside_the_taskbar() {
        assert_eq!(
            popup_bounds((2000, 20), MONITOR, work(0, 48, 2560, 1440), (510, 600), 12),
            work(1745, 60, 2255, 660)
        );
        assert_eq!(
            popup_bounds((20, 1300), MONITOR, work(48, 0, 2560, 1440), (510, 600), 12),
            work(60, 828, 570, 1428)
        );
        assert_eq!(
            popup_bounds((2540, 700), MONITOR, work(0, 0, 2512, 1440), (510, 600), 12),
            work(1990, 400, 2500, 1000)
        );
    }

    #[test]
    fn auto_hidden_taskbar_uses_the_anchor_edge() {
        assert_eq!(
            popup_bounds((2000, 1435), MONITOR, MONITOR, (510, 600), 12),
            work(1745, 828, 2255, 1428)
        );
    }

    #[test]
    fn secondary_monitor_coordinates_are_respected() {
        let monitor = Rect {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        };
        let work = work(-1920, 0, 0, 1040);
        assert_eq!(
            popup_bounds((-100, 1060), monitor, work, (340, 400), 8),
            Rect {
                left: -348,
                top: 632,
                right: -8,
                bottom: 1032
            }
        );
    }

    #[test]
    fn oversized_popup_fits_a_scaled_secondary_work_area() {
        let monitor = work(-640, -900, 0, 0);
        assert_eq!(
            popup_bounds(
                (-20, -20),
                monitor,
                work(-640, -900, 0, -80),
                (680, 1280),
                24
            ),
            work(-616, -876, -24, -104)
        );
    }
}
