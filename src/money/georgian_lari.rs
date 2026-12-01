use crate::{Icon, Layer::*};

pub fn georgian_lari() -> Icon {
    Icon::new(&[
        Line("M10 10V3"),
        Line("M14 10V3"),
        Line("M19 13a7 7 0 10-7 7"),
        Line("M5 20h14"),
    ])
}
