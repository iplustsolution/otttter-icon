use crate::{Icon, Layer::*};

pub fn square_axis_dashed_vertical() -> Icon {
    Icon::new(&[
        Line("M12 14v2"),
        Line("M12 20v2"),
        Line("M12 2v2"),
        Line("M12 8v2"),
        Line("M16 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-3"),
        Line("M8 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3"),
    ])
}
