use crate::{Icon, Layer::*};

pub fn divide() -> Icon {
    Icon::new(&[
        Line("M11 6a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M5 12L19 12"),
        Line("M11 18a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
