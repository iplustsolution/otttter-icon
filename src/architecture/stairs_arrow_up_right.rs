use crate::{Icon, Layer::*};

pub fn stairs_arrow_up_right() -> Icon {
    Icon::new(&[
        Line("M2 21h4a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1V7a1 1 0 0 1 1-1h4"),
        Line("M5 3h4v4"),
        Line("M9 3 3 9"),
    ])
}
