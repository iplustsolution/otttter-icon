use crate::{Icon, Layer::*};

pub fn cast() -> Icon {
    Icon::new(&[
        Line("M2 8V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-6"),
        Line("M2 12a9 9 0 0 1 8 8"),
        Line("M2 16a5 5 0 0 1 4 4"),
        Line("M2 20L2.01 20"),
    ])
}
