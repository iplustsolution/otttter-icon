use crate::{Icon, Layer::*};

pub fn list_plus() -> Icon {
    Icon::new(&[
        Line("M16 5H3"),
        Line("M11 12H3"),
        Line("M16 19H3"),
        Line("M18 9v6"),
        Line("M21 12h-6"),
    ])
}
