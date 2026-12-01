use crate::{Icon, Layer::*};

pub fn stroke_line_cap_butt() -> Icon {
    Icon::new(&[
        Line("M14 12h2"),
        Line("M2 12h2"),
        Line("M2 4h18a2 2 0 012 2v12a2 2 0 01-2 2H2"),
        Line("M20 12h2"),
        Line("M8 12h2"),
    ])
}
