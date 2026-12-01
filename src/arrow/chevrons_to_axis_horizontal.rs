use crate::{Icon, Layer::*};

pub fn chevrons_to_axis_horizontal() -> Icon {
    Icon::new(&[
        Line("m16 21-4-4-4 4"),
        Line("m16 3-4 4-4-4"),
        Line("M22 12H2"),
    ])
}
