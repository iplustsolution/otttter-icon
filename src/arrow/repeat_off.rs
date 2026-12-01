use crate::{Icon, Layer::*};

pub fn repeat_off() -> Icon {
    Icon::new(&[
        Line("M11.656 6H21l-4-4"),
        Line("M17.898 17.898A4 4 0 0 1 17 18H3l4-4"),
        Line("m2 2 20 20"),
        Line("M21 13v1a4 4 0 0 1-.171 1.159"),
        Line("m21 6-4 4"),
        Line("M3 11v-1a4 4 0 0 1 3.102-3.898"),
        Line("m7 22-4-4"),
    ])
}
