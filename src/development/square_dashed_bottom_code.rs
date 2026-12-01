use crate::{Icon, Layer::*};

pub fn square_dashed_bottom_code() -> Icon {
    Icon::new(&[
        Line("M10 9.5 8 12l2 2.5"),
        Line("M14 21h1"),
        Line("m14 9.5 2 2.5-2 2.5"),
        Line("M5 21a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2"),
        Line("M9 21h1"),
    ])
}
