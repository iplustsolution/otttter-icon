use crate::{Icon, Layer::*};

pub fn arrow_up_down() -> Icon {
    Icon::new(&[
        Line("m21 16-4 4-4-4"),
        Line("M17 20V4"),
        Line("m3 8 4-4 4 4"),
        Line("M7 4v16"),
    ])
}
