use crate::{Icon, Layer::*};

pub fn move_right() -> Icon {
    Icon::new(&[Line("M18 8L22 12L18 16"), Line("M2 12H22")])
}
