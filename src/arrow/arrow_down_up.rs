use crate::{Icon, Layer::*};

pub fn arrow_down_up() -> Icon {
    Icon::new(&[
        Line("m3 16 4 4 4-4"),
        Line("M7 20V4"),
        Line("m21 8-4-4-4 4"),
        Line("M17 4v16"),
    ])
}
