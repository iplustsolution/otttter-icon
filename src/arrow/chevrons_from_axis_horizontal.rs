use crate::{Icon, Layer::*};

pub fn chevrons_from_axis_horizontal() -> Icon {
    Icon::new(&[
        Line("M22 12H2"),
        Line("m8 17 4 4 4-4"),
        Line("m8 7 4-4 4 4"),
    ])
}
