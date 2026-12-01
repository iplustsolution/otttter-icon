use crate::{Icon, Layer::*};

pub fn arrow_left() -> Icon {
    Icon::new(&[Line("m12 19-7-7 7-7"), Line("M19 12H5")])
}
