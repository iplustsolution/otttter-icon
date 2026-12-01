use crate::{Icon, Layer::*};

pub fn square_dashed_x_corner() -> Icon {
    Icon::new(&[
        Line("M14 3h1"),
        Line("m16 16 5 5"),
        Line("M19 3a2 2 0 012 2"),
        Line("m21 16-5 5"),
        Line("M21 9v1"),
        Line("M3 14v1"),
        Line("M3 9v1"),
        Line("M5 21a2 2 0 01-2-2"),
        Line("M5 3a2 2 0 00-2 2"),
        Line("M9 21h1"),
        Line("M9 3h1"),
    ])
}
