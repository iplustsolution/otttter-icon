use crate::{Icon, Layer::*};

pub fn arrows_from_axis_dashed_horizontal() -> Icon {
    Icon::new(&[
        Line("M10 12H8"),
        Line("M12 16v6"),
        Line("M12 2v6"),
        Line("M16 12h-2"),
        Line("M22 12h-2"),
        Line("M4 12H2"),
        Line("m9 19 3 3 3-3"),
        Line("m9 5 3-3 3 3"),
    ])
}
