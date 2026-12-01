use crate::{Icon, Layer::*};

pub fn check_line() -> Icon {
    Icon::new(&[Line("M20 4L9 15"), Line("M21 19L3 19"), Line("M9 15L4 10")])
}
