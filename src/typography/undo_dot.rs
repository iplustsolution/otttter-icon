use crate::{Icon, Layer::*};

pub fn undo_dot() -> Icon {
    Icon::new(&[
        Line("M21 17a9 9 0 0 0-15-6.7L3 13"),
        Line("M3 7v6h6"),
        Line("M11 17a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
