use crate::{Icon, Layer::*};

pub fn square_arrow_up_right_enter() -> Icon {
    Icon::new(&[
        Line("M13 17v-6H7"),
        Line("M3 15.33V5a2 2 0 012-2h14a2 2 0 012 2v14a2 2 0 01-2 2H8.67"),
        Line("m4 20 9-9"),
    ])
}
