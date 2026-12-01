use crate::{Icon, Layer::*};

pub fn rotate_ccw_clock() -> Icon {
    Icon::new(&[
        Line("M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"),
        Line("M3 3v5h5"),
        Line("M12 7v5l4 2"),
    ])
}
