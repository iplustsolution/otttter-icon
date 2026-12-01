use crate::{Icon, Layer::*};

pub fn arrow_left_from_line() -> Icon {
    Icon::new(&[Line("m9 6-6 6 6 6"), Line("M3 12h14"), Line("M21 19V5")])
}
