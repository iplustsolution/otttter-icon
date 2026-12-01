use crate::{Icon, Layer::*};

pub fn square_arrow_down_left_exit() -> Icon {
    Icon::new(&[
        Line("M13 21h6a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v6"),
        Line("m3 21 9-9"),
        Line("M9 21H3v-6"),
    ])
}
