use crate::{Icon, Layer::*};

pub fn sun_snow() -> Icon {
    Icon::new(&[
        Line("M10 21v-1"),
        Line("M10 4V3"),
        Line("M10 9a3 3 0 0 0 0 6"),
        Line("m14 20 1.25-2.5L18 18"),
        Line("m14 4 1.25 2.5L18 6"),
        Line("m17 21-3-6 1.5-3H22"),
        Line("m17 3-3 6 1.5 3"),
        Line("M2 12h1"),
        Line("m20 10-1.5 2 1.5 2"),
        Line("m3.64 18.36.7-.7"),
        Line("m4.34 6.34-.7-.7"),
    ])
}
