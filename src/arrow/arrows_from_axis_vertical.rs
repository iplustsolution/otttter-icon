use crate::{Icon, Layer::*};

pub fn arrows_from_axis_vertical() -> Icon {
    Icon::new(&[
        Line("M12 22V2"),
        Line("m19 15 3-3-3-3"),
        Line("M22 12h-6"),
        Line("m5 15-3-3 3-3"),
        Line("M8 12H2"),
    ])
}
