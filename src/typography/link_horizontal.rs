use crate::{Icon, Layer::*};

pub fn link_horizontal() -> Icon {
    Icon::new(&[
        Line("M9 17H7A5 5 0 0 1 7 7h2"),
        Line("M15 7h2a5 5 0 1 1 0 10h-2"),
        Line("M8 12L16 12"),
    ])
}
