use crate::{Icon, Layer::*};

pub fn separator_horizontal() -> Icon {
    Icon::new(&[
        Line("m16 16-4 4-4-4"),
        Line("M3 12h18"),
        Line("m8 8 4-4 4 4"),
    ])
}
