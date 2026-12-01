use crate::{Icon, Layer::*};

pub fn alarm_clock_plus() -> Icon {
    Icon::new(&[
        Shadow("M5.28 22.3A6.72 0.6 0 1 1 18.72 22.3A6.72 0.6 0 1 1 5.28 22.3Z"),
        Body("M4 13a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Highlight("M7.238 10.978A2.3 1.265 -40 1 1 10.762 8.022A2.3 1.265 -40 1 1 7.238 10.978Z"),
        Line("M4 13a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Line("M5 3 2 6"),
        Line("m22 6-3-3"),
        Line("M6.38 18.7 4 21"),
        Line("M17.64 18.67 20 21"),
        Line("M12 10v6"),
        Line("M9 13h6"),
    ])
}
