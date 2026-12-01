use crate::{Icon, Layer::*};

pub fn grip() -> Icon {
    Icon::new(&[
        Line("M11 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M18 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M4 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M11 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M18 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M4 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M11 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M18 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
        Line("M4 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
