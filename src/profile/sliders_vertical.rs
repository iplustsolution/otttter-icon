use crate::{Icon, Layer::*};

pub fn sliders_vertical() -> Icon {
    Icon::new(&[
        Line("M10 8h4"),
        Line("M12 21v-9"),
        Line("M12 8V3"),
        Line("M17 16h4"),
        Line("M19 12V3"),
        Line("M19 21v-5"),
        Line("M3 14h4"),
        Line("M5 10V3"),
        Line("M5 21v-7"),
    ])
}
