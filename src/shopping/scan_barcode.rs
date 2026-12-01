use crate::{Icon, Layer::*};

pub fn scan_barcode() -> Icon {
    Icon::new(&[
        Line("M3 7V5a2 2 0 0 1 2-2h2"),
        Line("M17 3h2a2 2 0 0 1 2 2v2"),
        Line("M21 17v2a2 2 0 0 1-2 2h-2"),
        Line("M7 21H5a2 2 0 0 1-2-2v-2"),
        Line("M8 7v10"),
        Line("M12 7v10"),
        Line("M17 7v10"),
    ])
}
