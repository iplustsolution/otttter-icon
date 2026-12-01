use crate::{Icon, Layer::*};

pub fn corner_right_down() -> Icon {
    Icon::new(&[Line("m10 15 5 5 5-5"), Line("M4 4h7a4 4 0 0 1 4 4v12")])
}
