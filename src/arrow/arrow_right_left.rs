use crate::{Icon, Layer::*};

pub fn arrow_right_left() -> Icon {
    Icon::new(&[
        Line("m16 3 4 4-4 4"),
        Line("M20 7H4"),
        Line("m8 21-4-4 4-4"),
        Line("M4 17h16"),
    ])
}
