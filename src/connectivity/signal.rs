use crate::{Icon, Layer::*};

pub fn signal() -> Icon {
    Icon::new(&[
        Line("M2 20h.01"),
        Line("M7 20v-4"),
        Line("M12 20v-8"),
        Line("M17 20V8"),
        Line("M22 4v16"),
    ])
}
