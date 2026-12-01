use crate::{Icon, Layer::*};

pub fn redo() -> Icon {
    Icon::new(&[
        Line("M21 7v6h-6"),
        Line("M3 17a9 9 0 0 1 9-9 9 9 0 0 1 6 2.3l3 2.7"),
    ])
}
