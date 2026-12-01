use crate::{Icon, Layer::*};

pub fn chevrons_to_axis_dashed_horizontal() -> Icon {
    Icon::new(&[
        Line("M10 12H8"),
        Line("M16 12h-2"),
        Line("m16 21-4-4-4 4"),
        Line("m16 3-4 4-4-4"),
        Line("M22 12h-2"),
        Line("M4 12H2"),
    ])
}
