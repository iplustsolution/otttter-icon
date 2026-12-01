use crate::{Icon, Layer::*};

pub fn separator_vertical() -> Icon {
    Icon::new(&[
        Line("M12 3v18"),
        Line("m16 16 4-4-4-4"),
        Line("m8 8-4 4 4 4"),
    ])
}
