use crate::{Icon, Layer::*};

pub fn tornado() -> Icon {
    Icon::new(&[
        Line("M21 4H3"),
        Line("M18 8H6"),
        Line("M19 12H9"),
        Line("M16 16h-6"),
        Line("M11 20H9"),
    ])
}
