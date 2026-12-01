use crate::{Icon, Layer::*};

pub fn grip_horizontal() -> Icon {
    Icon::new(&[
        Line("M11 9a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M18 9a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M4 9a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M11 15a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M18 15a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M4 15a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
