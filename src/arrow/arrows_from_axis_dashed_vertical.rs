use crate::{Icon, Layer::*};

pub fn arrows_from_axis_dashed_vertical() -> Icon {
    Icon::new(&[
        Line("M12 10V8"),
        Line("M12 16v-2"),
        Line("M12 22v-2"),
        Line("M12 4V2"),
        Line("m19 15 3-3-3-3"),
        Line("M22 12h-6"),
        Line("m5 15-3-3 3-3"),
        Line("M8 12H2"),
    ])
}
