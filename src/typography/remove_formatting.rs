use crate::{Icon, Layer::*};

pub fn remove_formatting() -> Icon {
    Icon::new(&[
        Line("M4 7V4h16v3"),
        Line("M5 20h6"),
        Line("M13 4 8 20"),
        Line("m15 15 5 5"),
        Line("m20 15-5 5"),
    ])
}
