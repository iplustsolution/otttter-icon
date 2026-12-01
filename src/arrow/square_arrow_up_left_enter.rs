use crate::{Icon, Layer::*};

pub fn square_arrow_up_left_enter() -> Icon {
    Icon::new(&[
        Line("M15.33 21H5a2 2 0 01-2-2V5a2 2 0 012-2h14a2 2 0 012 2v10.33"),
        Line("M17 11h-6v6"),
        Line("m20 20-9-9"),
    ])
}
