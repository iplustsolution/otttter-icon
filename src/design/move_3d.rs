use crate::{Icon, Layer::*};

pub fn move_3d() -> Icon {
    Icon::new(&[
        Line("M5 3v16h16"),
        Line("m5 19 6-6"),
        Line("m2 6 3-3 3 3"),
        Line("m18 16 3 3-3 3"),
    ])
}
