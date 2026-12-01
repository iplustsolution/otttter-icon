use crate::{Icon, Layer::*};

pub fn square_arrow_up_left_exit() -> Icon {
    Icon::new(&[
        Line("M13 3h6a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-6"),
        Line("m3 3 9 9"),
        Line("M3 9V3h6"),
    ])
}
