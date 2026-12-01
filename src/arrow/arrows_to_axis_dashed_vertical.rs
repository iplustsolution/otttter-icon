use crate::{Icon, Layer::*};

pub fn arrows_to_axis_dashed_vertical() -> Icon {
    Icon::new(&[
        Line("M12 10V8"),
        Line("M12 16v-2"),
        Line("M12 22v-2"),
        Line("M12 4V2"),
        Line("M16 12h6"),
        Line("m19 15-3-3 3-3"),
        Line("M2 12h6"),
        Line("m5 15 3-3-3-3"),
    ])
}
