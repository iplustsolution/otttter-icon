use crate::{Icon, Layer::*};

pub fn square_arrow_right_exit() -> Icon {
    Icon::new(&[
        Line("M11 12h10"),
        Line("m17 16 4-4-4-4"),
        Line("M21 6.33V5a2 2 0 00-2-2H5a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2v-1.33"),
    ])
}
