use crate::{Icon, Layer::*};

pub fn arrow_down_left() -> Icon {
    Icon::new(&[Line("M17 7 7 17"), Line("M17 17H7V7")])
}
