use crate::{Icon, Layer::*};

pub fn grip_vertical() -> Icon {
    Icon::new(&[
        Line("M8 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M8 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M8 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M14 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M14 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M14 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
