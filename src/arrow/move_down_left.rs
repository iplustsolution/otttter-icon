use crate::{Icon, Layer::*};

pub fn move_down_left() -> Icon {
    Icon::new(&[Line("M11 19H5V13"), Line("M19 5L5 19")])
}
