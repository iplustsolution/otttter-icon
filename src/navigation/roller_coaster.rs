use crate::{Icon, Layer::*};

pub fn roller_coaster() -> Icon {
    Icon::new(&[
        Line("M6 19V5"),
        Line("M10 19V6.8"),
        Line("M14 19v-7.8"),
        Line("M18 5v4"),
        Line("M18 19v-6"),
        Line("M22 19V9"),
        Line("M2 19V9a4 4 0 0 1 4-4c2 0 4 1.33 6 4s4 4 6 4a4 4 0 1 0-3-6.65"),
    ])
}
