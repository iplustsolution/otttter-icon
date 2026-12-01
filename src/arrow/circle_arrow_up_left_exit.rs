use crate::{Icon, Layer::*};

pub fn circle_arrow_up_left_exit() -> Icon {
    Icon::new(&[
        Line("M2 8V2h6"),
        Line("m2 2 10 10"),
        Line("M12 2A10 10 0 1 1 2 12"),
    ])
}
