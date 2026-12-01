use crate::{Icon, Layer::*};

pub fn circle_arrow_down_left_exit() -> Icon {
    Icon::new(&[
        Line("M2 12a10 10 0 1 1 10 10"),
        Line("m2 22 10-10"),
        Line("M8 22H2v-6"),
    ])
}
