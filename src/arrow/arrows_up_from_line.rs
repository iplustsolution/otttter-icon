use crate::{Icon, Layer::*};

pub fn arrows_up_from_line() -> Icon {
    Icon::new(&[
        Line("m4 6 3-3 3 3"),
        Line("M7 17V3"),
        Line("m14 6 3-3 3 3"),
        Line("M17 17V3"),
        Line("M4 21h16"),
    ])
}
