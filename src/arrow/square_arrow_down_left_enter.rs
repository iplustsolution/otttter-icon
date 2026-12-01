use crate::{Icon, Layer::*};

pub fn square_arrow_down_left_enter() -> Icon {
    Icon::new(&[
        Line("M11 7v6h6"),
        Line("m20 4-9 9"),
        Line("M21 8.67V19a2 2 0 01-2 2H5a2 2 0 01-2-2V5a2 2 0 012-2h10.33"),
    ])
}
