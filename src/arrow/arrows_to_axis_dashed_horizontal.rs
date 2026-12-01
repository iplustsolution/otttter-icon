use crate::{Icon, Layer::*};

pub fn arrows_to_axis_dashed_horizontal() -> Icon {
    Icon::new(&[
        Line("M10 12H8"),
        Line("M12 22v-6"),
        Line("M12 8V2"),
        Line("m15 19-3-3-3 3"),
        Line("m15 5-3 3-3-3"),
        Line("M16 12h-2"),
        Line("M22 12h-2"),
        Line("M4 12H2"),
    ])
}
