use crate::{Icon, Layer::*};

pub fn chevrons_right_left() -> Icon {
    Icon::new(&[Line("m20 17-5-5 5-5"), Line("m4 17 5-5-5-5")])
}
