use crate::{Icon, Layer::*};

pub fn stairs_arrow_down_left() -> Icon {
    Icon::new(&[
        Line("M2 21h4a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1v-3a1 1 0 0 1 1-1h3a1 1 0 0 0 1-1V7a1 1 0 0 1 1-1h4"),
        Line("m3 9 6-6"),
        Line("M7 9H3V5"),
    ])
}
