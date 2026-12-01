use crate::{Icon, Layer::*};

pub fn barcode() -> Icon {
    Icon::new(&[
        Line("M3 5v14"),
        Line("M8 5v14"),
        Line("M12 5v14"),
        Line("M17 5v14"),
        Line("M21 5v14"),
    ])
}
