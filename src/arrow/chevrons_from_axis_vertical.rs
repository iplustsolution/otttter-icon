use crate::{Icon, Layer::*};

pub fn chevrons_from_axis_vertical() -> Icon {
    Icon::new(&[
        Line("M12 2v20"),
        Line("m17 8 4 4-4 4"),
        Line("m7 8-4 4 4 4"),
    ])
}
