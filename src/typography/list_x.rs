use crate::{Icon, Layer::*};

pub fn list_x() -> Icon {
    Icon::new(&[
        Line("M16 5H3"),
        Line("M11 12H3"),
        Line("M16 19H3"),
        Line("m15.5 9.5 5 5"),
        Line("m20.5 9.5-5 5"),
    ])
}
