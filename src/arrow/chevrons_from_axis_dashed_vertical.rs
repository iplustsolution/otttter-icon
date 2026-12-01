use crate::{Icon, Layer::*};

pub fn chevrons_from_axis_dashed_vertical() -> Icon {
    Icon::new(&[
        Line("M12 14v2"),
        Line("M12 20v2"),
        Line("M12 2v2"),
        Line("M12 8v2"),
        Line("m17 8 4 4-4 4"),
        Line("m7 8-4 4 4 4"),
    ])
}
