use crate::{Icon, Layer::*};

pub fn battery_exclamation_point() -> Icon {
    Icon::new(&[
        Line("M10 16h.01"),
        Line("M10 8v4"),
        Line("M14 6h2a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2"),
        Line("M22 14v-4"),
        Line("M6 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h2"),
    ])
}
