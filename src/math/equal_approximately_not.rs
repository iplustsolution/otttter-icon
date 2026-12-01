use crate::{Icon, Layer::*};

pub fn equal_approximately_not() -> Icon {
    Icon::new(&[
        Line("M5 15a6.5 6.5 0 0 1 7 0 6.5 6.5 0 0 0 7 0"),
        Line("M5 9a6.5 6.5 0 0 1 7 0 6.5 6.5 0 0 0 7 0"),
        Line("M19 5L5 19"),
    ])
}
