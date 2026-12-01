use crate::{Icon, Layer::*};

pub fn arrow_up_right() -> Icon {
    Icon::new(&[Line("M7 7h10v10"), Line("M7 17 17 7")])
}
