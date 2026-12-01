use crate::{Icon, Layer::*};

pub fn circle_arrow_up_right_exit() -> Icon {
    Icon::new(&[
        Line("M22 12A10 10 0 1 1 12 2"),
        Line("M22 2 12 12"),
        Line("M16 2h6v6"),
    ])
}
