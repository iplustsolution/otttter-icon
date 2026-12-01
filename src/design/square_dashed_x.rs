use crate::{Icon, Layer::*};

pub fn square_dashed_x() -> Icon {
    Icon::new(&[
        Line("M14 21h1"),
        Line("M14 3h1"),
        Line("M19 3a2 2 0 012 2"),
        Line("M21 14v1"),
        Line("M21 19a2 2 0 01-2 2"),
        Line("M21 9v1"),
        Line("M3 14v1"),
        Line("M3 9v1"),
        Line("M5 21a2 2 0 01-2-2"),
        Line("M5 3a2 2 0 00-2 2"),
        Line("m9 15 6-6"),
        Line("M9 21h1"),
        Line("M9 3h1"),
        Line("m9 9 6 6"),
    ])
}
