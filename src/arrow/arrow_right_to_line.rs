use crate::{Icon, Layer::*};

pub fn arrow_right_to_line() -> Icon {
    Icon::new(&[Line("M17 12H3"), Line("m11 18 6-6-6-6"), Line("M21 5v14")])
}
