use crate::{Icon, Layer::*};

pub fn pi() -> Icon {
    Icon::new(&[
        Line("M9 4L9 20"),
        Line("M4 7c0-1.7 1.3-3 3-3h13"),
        Line("M18 20c-1.7 0-3-1.3-3-3V4"),
    ])
}
