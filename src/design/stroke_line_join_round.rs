use crate::{Icon, Layer::*};

pub fn stroke_line_join_round() -> Icon {
    Icon::new(&[
        Line("M11 21v-2.002"),
        Line("M3 3h8a10 10 0 0110 10v8"),
        Line("M5 13H3"),
        Line("M9 13h1a1 1 0 011 1v1"),
    ])
}
