use crate::{Icon, Layer::*};

pub fn square_axis_dashed_horizontal() -> Icon {
    Icon::new(&[
        Line("M10 12H8"),
        Line("M16 12h-2"),
        Line("M21 16v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3"),
        Line("M21 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v3"),
        Line("M22 12h-2"),
        Line("M4 12H2"),
    ])
}
