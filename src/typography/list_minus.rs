use crate::{Icon, Layer::*};

pub fn list_minus() -> Icon {
    Icon::new(&[
        Line("M16 5H3"),
        Line("M11 12H3"),
        Line("M16 19H3"),
        Line("M21 12h-6"),
    ])
}
