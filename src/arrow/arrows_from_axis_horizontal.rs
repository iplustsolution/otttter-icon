use crate::{Icon, Layer::*};

pub fn arrows_from_axis_horizontal() -> Icon {
    Icon::new(&[
        Line("M12 16v6"),
        Line("M12 2v6"),
        Line("m15 19-3 3-3-3"),
        Line("m15 5-3-3-3 3"),
        Line("M22 12H2"),
    ])
}
