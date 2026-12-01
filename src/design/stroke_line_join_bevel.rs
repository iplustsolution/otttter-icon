use crate::{Icon, Layer::*};

pub fn stroke_line_join_bevel() -> Icon {
    Icon::new(&[
        Line("M11 21v-2.002"),
        Line("M3 3h8.002a2.4 2.4 0 011.704.706l7.588 7.588A2.4 2.4 0 0121 12.998V21"),
        Line("M5 13H3"),
        Line("M9 13h1a1 1 0 011 1v1"),
    ])
}
