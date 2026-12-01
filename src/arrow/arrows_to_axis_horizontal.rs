use crate::{Icon, Layer::*};

pub fn arrows_to_axis_horizontal() -> Icon {
    Icon::new(&[
        Line("M12 22v-6"),
        Line("M12 8V2"),
        Line("m15 19-3-3-3 3"),
        Line("m15 5-3 3-3-3"),
        Line("M22 12H2"),
    ])
}
