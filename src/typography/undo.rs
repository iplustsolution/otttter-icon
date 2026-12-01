use crate::{Icon, Layer::*};

pub fn undo() -> Icon {
    Icon::new(&[
        Line("M3 7v6h6"),
        Line("M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"),
    ])
}
