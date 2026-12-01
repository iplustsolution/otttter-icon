use crate::{Icon, Layer::*};

pub fn person_arms_spread() -> Icon {
    Icon::new(&[
        Line("M12 8v6"),
        Line("m16 21-.59-1.27A32.6 32.6 0 0012 14a32.6 32.6 0 00-3.41 5.73L8 21"),
        Line("M5 6s3.5 2 7 2 7-2 7-2"),
        Line("M11 4a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
