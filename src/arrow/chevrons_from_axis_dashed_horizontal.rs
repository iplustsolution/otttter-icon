use crate::{Icon, Layer::*};

pub fn chevrons_from_axis_dashed_horizontal() -> Icon {
    Icon::new(&[
        Line("M10 12H8"),
        Line("M16 12h-2"),
        Line("M22 12h-2"),
        Line("M4 12H2"),
        Line("m8 17 4 4 4-4"),
        Line("m8 7 4-4 4 4"),
    ])
}
