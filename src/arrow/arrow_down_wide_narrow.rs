use crate::{Icon, Layer::*};

pub fn arrow_down_wide_narrow() -> Icon {
    Icon::new(&[
        Line("m3 16 4 4 4-4"),
        Line("M7 20V4"),
        Line("M11 4h10"),
        Line("M11 8h7"),
        Line("M11 12h4"),
    ])
}
