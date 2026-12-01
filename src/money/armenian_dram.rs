use crate::{Icon, Layer::*};

pub fn armenian_dram() -> Icon {
    Icon::new(&[
        Line("M11 10h8"),
        Line("M11 14h8"),
        Line("M17 20V10a6 6 0 0 0-12 0"),
    ])
}
