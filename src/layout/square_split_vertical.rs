use crate::{Icon, Layer::*};

pub fn square_split_vertical() -> Icon {
    Icon::new(&[
        Line("M2 12h20"),
        Line("M21 16v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3"),
        Line("M3 8V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v3"),
    ])
}
