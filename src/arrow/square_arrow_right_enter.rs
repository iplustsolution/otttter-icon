use crate::{Icon, Layer::*};

pub fn square_arrow_right_enter() -> Icon {
    Icon::new(&[
        Line("M3 12h10"),
        Line("M3 8V5a2 2 0 012-2h14a2 2 0 012 2v14a2 2 0 01-2 2H5a2 2 0 01-2-2v-3"),
        Line("m9 16 4-4-4-4"),
    ])
}
