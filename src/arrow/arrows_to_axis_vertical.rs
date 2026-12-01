use crate::{Icon, Layer::*};

pub fn arrows_to_axis_vertical() -> Icon {
    Icon::new(&[
        Line("M12 22V2"),
        Line("M16 12h6"),
        Line("m19 15-3-3 3-3"),
        Line("M2 12h6"),
        Line("m5 15 3-3-3-3"),
    ])
}
