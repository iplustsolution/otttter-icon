use crate::{Icon, Layer::*};

pub fn usb() -> Icon {
    Icon::new(&[
        Line("M9 7a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M3 20a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M4.7 19.3 19 5"),
        Line("m21 3-3 1 2 2Z"),
        Line("M9.26 7.68 5 12l2 5"),
        Line("m10 14 5 2 3.5-3.5"),
        Line("m18 12 1-1 1 1-1 1Z"),
    ])
}
