use crate::{Icon, Layer::*};

pub fn stroke_line_cap_square() -> Icon {
    Icon::new(&[
        Line("M13.99 12H14"),
        Line("M2 12h2"),
        Line("M2 4h18a2 2 0 012 2v12a2 2 0 01-2 2H2"),
        Line("M8 12h2"),
    ])
}
