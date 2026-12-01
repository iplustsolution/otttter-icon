use crate::{Icon, Layer::*};

pub fn laser() -> Icon {
    Icon::new(&[
        Line("m13 8 .95-.95"),
        Line("M13.95 16.95 13 16"),
        Line("M22 12h-9"),
        Line("M4 12H2"),
        Line("M4.05 16.95 5 16"),
        Line("m5 8-.95-.95"),
        Line("M9 12h.01"),
        Line("M9 19v-2"),
        Line("M9 7V5"),
    ])
}
