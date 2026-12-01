use crate::{Icon, Layer::*};

pub fn stroke_line_cap_round() -> Icon {
    Icon::new(&[
        Line("M13.99 12H14"),
        Line("M2 12h2"),
        Line("M2 4h12a8 8 0 010 16H2"),
        Line("M8 12h2"),
    ])
}
