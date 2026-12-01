use crate::{Icon, Layer::*};

pub fn maximize_2() -> Icon {
    Icon::new(&[
        Line("M15 3h6v6"),
        Line("m21 3-7 7"),
        Line("m3 21 7-7"),
        Line("M9 21H3v-6"),
    ])
}
