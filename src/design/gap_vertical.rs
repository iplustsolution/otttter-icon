use crate::{Icon, Layer::*};

pub fn gap_vertical() -> Icon {
    Icon::new(&[
        Line("M2 12h2"),
        Line("M8 12h2"),
        Line("M14 12h2"),
        Line("M20 12h2"),
        Line("M3 21v-3a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v3"),
        Line("M3 3v3a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V3"),
    ])
}
