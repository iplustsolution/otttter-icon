use crate::{Icon, Layer::*};

pub fn link_broken() -> Icon {
    Icon::new(&[
        Line("m11 6 1.5-1.5a5 5 0 018.415 3.51A5 5 0 0119.5 11.5L18 13"),
        Line("m13 18-1.5 1.5a5 5 0 01-8.415-3.51A5 5 0 014.5 12.5L6 11"),
        Line("M17 20v2"),
        Line("M2 7h2"),
        Line("M20 17h2"),
        Line("M7 2v2"),
    ])
}
