use crate::{Icon, Layer::*};

pub fn calendar_sync() -> Icon {
    Icon::new(&[
        Line("M11 10v4h4"),
        Line("m11 14 1.535-1.605a5 5 0 018 1.5"),
        Line("M16 2v3"),
        Line("m21 18-1.535 1.605a5 5 0 01-8-1.5"),
        Line("M21 22v-4h-4"),
        Line("M21 8.517V5a2 2 0 00-2-2H5a2 2 0 00-2 2v14a2 2 0 002 2h3.517"),
        Line("M3 9h4"),
        Line("M8 2v3"),
    ])
}
