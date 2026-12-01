use crate::{Icon, Layer::*};

pub fn arrow_left_right() -> Icon {
    Icon::new(&[
        Line("M8 3 4 7l4 4"),
        Line("M4 7h16"),
        Line("m16 21 4-4-4-4"),
        Line("M20 17H4"),
    ])
}
