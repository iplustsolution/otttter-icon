use crate::{Icon, Layer::*};

pub fn check_circle() -> Icon {
    Icon::new(&[
        Line("M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0Z"),
        Line("m8 12.3 2.7 2.7L16 9.7"),
    ])
    .stroke_width(1.9)
}
