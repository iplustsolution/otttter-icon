use crate::{Icon, Layer::*};

pub fn scan_text() -> Icon {
    Icon::new(&[
        Line("M3 7V5a2 2 0 0 1 2-2h2"),
        Line("M17 3h2a2 2 0 0 1 2 2v2"),
        Line("M21 17v2a2 2 0 0 1-2 2h-2"),
        Line("M7 21H5a2 2 0 0 1-2-2v-2"),
        Line("M7 8h8"),
        Line("M7 12h10"),
        Line("M7 16h6"),
    ])
}
