use crate::{Icon, Layer::*};

pub fn minimize_2() -> Icon {
    Icon::new(&[
        Line("m14 10 7-7"),
        Line("M20 10h-6V4"),
        Line("m3 21 7-7"),
        Line("M4 14h6v6"),
    ])
}
