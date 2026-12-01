use crate::{Icon, Layer::*};

pub fn arrow_right_from_line() -> Icon {
    Icon::new(&[Line("M3 5v14"), Line("M21 12H7"), Line("m15 18 6-6-6-6")])
}
