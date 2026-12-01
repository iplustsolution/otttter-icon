use crate::{Icon, Layer::*};

pub fn arrow_up_left() -> Icon {
    Icon::new(&[Line("M7 17V7h10"), Line("M17 17 7 7")])
}
