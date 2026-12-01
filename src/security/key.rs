use crate::{Icon, Layer::*};

pub fn key() -> Icon {
    Icon::new(&[
        Line("M4 15a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Line("m10.8 12.2 8.7-8.7M16 7l2.5 2.5M14 9l2 2"),
    ])
    .stroke_width(1.9)
}
