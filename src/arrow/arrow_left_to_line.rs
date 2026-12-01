use crate::{Icon, Layer::*};

pub fn arrow_left_to_line() -> Icon {
    Icon::new(&[Line("M3 19V5"), Line("m13 6-6 6 6 6"), Line("M7 12h14")])
}
