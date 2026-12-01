use crate::{Icon, Layer::*};

pub fn rotate_cw_clock() -> Icon {
    Icon::new(&[
        Line("M12 7v5l4 2"),
        Line("M16 8h5V3"),
        Line("m21 8-2.3-2.3A9.7 9.7 0 0012 3a9 9 0 109 9"),
    ])
}
