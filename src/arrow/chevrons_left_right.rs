use crate::{Icon, Layer::*};

pub fn chevrons_left_right() -> Icon {
    Icon::new(&[Line("m9 7-5 5 5 5"), Line("m15 7 5 5-5 5")])
}
