use crate::{Icon, Layer::*};

pub fn link_horizontal_off() -> Icon {
    Icon::new(&[
        Line("M9 17H7A5 5 0 0 1 7 7"),
        Line("M15 7h2a5 5 0 0 1 4 8"),
        Line("M8 12L12 12"),
        Line("M2 2L22 22"),
    ])
}
