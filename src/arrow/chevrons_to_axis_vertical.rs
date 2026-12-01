use crate::{Icon, Layer::*};

pub fn chevrons_to_axis_vertical() -> Icon {
    Icon::new(&[
        Line("M12 2v20"),
        Line("m21 8-4 4 4 4"),
        Line("m3 8 4 4-4 4"),
    ])
}
