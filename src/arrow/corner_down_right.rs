use crate::{Icon, Layer::*};

pub fn corner_down_right() -> Icon {
    Icon::new(&[Line("m15 10 5 5-5 5"), Line("M4 4v7a4 4 0 0 0 4 4h12")])
}
