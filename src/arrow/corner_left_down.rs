use crate::{Icon, Layer::*};

pub fn corner_left_down() -> Icon {
    Icon::new(&[Line("m14 15-5 5-5-5"), Line("M20 4h-7a4 4 0 0 0-4 4v12")])
}
