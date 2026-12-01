use crate::{Icon, Layer::*};

pub fn align_center_horizontal() -> Icon {
    Icon::new(&[
        Line("M2 12h20"),
        Line("M10 16v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-4"),
        Line("M10 8V4a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v4"),
        Line("M20 16v1a2 2 0 0 1-2 2h-2a2 2 0 0 1-2-2v-1"),
        Line("M14 8V7c0-1.1.9-2 2-2h2a2 2 0 0 1 2 2v1"),
    ])
}
