use crate::{Icon, Layer::*};

pub fn arrow_down_from_line() -> Icon {
    Icon::new(&[Line("M19 3H5"), Line("M12 21V7"), Line("m6 15 6 6 6-6")])
}
