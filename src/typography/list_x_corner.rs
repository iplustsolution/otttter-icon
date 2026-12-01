use crate::{Icon, Layer::*};

pub fn list_x_corner() -> Icon {
    Icon::new(&[
        Line("m15 16 5 5"),
        Line("M16 12H3"),
        Line("M16 5H3"),
        Line("m20 16-5 5"),
        Line("M3 19h8.5"),
    ])
}
