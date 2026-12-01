use crate::{Icon, Layer::*};

pub fn arrow_up_from_dot() -> Icon {
    Icon::new(&[
        Line("m5 9 7-7 7 7"),
        Line("M12 16V2"),
        Line("M11 21a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
