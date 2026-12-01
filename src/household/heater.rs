use crate::{Icon, Layer::*};

pub fn heater() -> Icon {
    Icon::new(&[
        Line("M11 8c2-3-2-3 0-6"),
        Line("M15.5 8c2-3-2-3 0-6"),
        Line("M6 10h.01"),
        Line("M6 14h.01"),
        Line("M10 16v-4"),
        Line("M14 16v-4"),
        Line("M18 16v-4"),
        Line("M20 6a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h3"),
        Line("M5 20v2"),
        Line("M19 20v2"),
    ])
}
