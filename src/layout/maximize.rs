use crate::{Icon, Layer::*};

pub fn maximize() -> Icon {
    Icon::new(&[
        Line("M8 3H5a2 2 0 0 0-2 2v3"),
        Line("M21 8V5a2 2 0 0 0-2-2h-3"),
        Line("M3 16v3a2 2 0 0 0 2 2h3"),
        Line("M16 21h3a2 2 0 0 0 2-2v-3"),
    ])
}
