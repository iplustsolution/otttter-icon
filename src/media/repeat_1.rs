use crate::{Icon, Layer::*};

pub fn repeat_1() -> Icon {
    Icon::new(&[
        Line("m17 2 4 4-4 4"),
        Line("M3 11v-1a4 4 0 0 1 4-4h14"),
        Line("m7 22-4-4 4-4"),
        Line("M21 13v1a4 4 0 0 1-4 4H3"),
        Line("M11 10h1v4"),
    ])
}
