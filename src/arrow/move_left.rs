use crate::{Icon, Layer::*};

pub fn move_left() -> Icon {
    Icon::new(&[Line("M6 8L2 12L6 16"), Line("M2 12H22")])
}
