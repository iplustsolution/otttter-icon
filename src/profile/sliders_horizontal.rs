use crate::{Icon, Layer::*};

pub fn sliders_horizontal() -> Icon {
    Icon::new(&[
        Line("M10 5H3"),
        Line("M12 19H3"),
        Line("M14 3v4"),
        Line("M16 17v4"),
        Line("M21 12h-9"),
        Line("M21 19h-5"),
        Line("M21 5h-7"),
        Line("M8 10v4"),
        Line("M8 12H3"),
    ])
}
