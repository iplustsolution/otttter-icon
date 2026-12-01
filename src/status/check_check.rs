use crate::{Icon, Layer::*};

pub fn check_check() -> Icon {
    Icon::new(&[Line("M18 6 7 17l-5-5"), Line("m22 10-7.5 7.5L13 16")])
}
