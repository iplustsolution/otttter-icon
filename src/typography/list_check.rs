use crate::{Icon, Layer::*};

pub fn list_check() -> Icon {
    Icon::new(&[
        Line("M16 5H3"),
        Line("M16 12H3"),
        Line("M11 19H3"),
        Line("m15 18 2 2 4-4"),
    ])
}
