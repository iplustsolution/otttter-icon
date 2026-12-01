use crate::{Icon, Layer::*};

pub fn arrow_down_right() -> Icon {
    Icon::new(&[Line("m7 7 10 10"), Line("M17 7v10H7")])
}
