use crate::{Icon, Layer::*};

pub fn arrow_down_to_line() -> Icon {
    Icon::new(&[Line("M12 17V3"), Line("m6 11 6 6 6-6"), Line("M19 21H5")])
}
