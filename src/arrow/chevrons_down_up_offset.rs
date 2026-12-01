use crate::{Icon, Layer::*};

pub fn chevrons_down_up_offset() -> Icon {
    Icon::new(&[Line("m11 17 5-5 5 5"), Line("m3 7 5 5 5-5")])
}
