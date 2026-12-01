use crate::{Icon, Layer::*};

pub fn corner_up_right() -> Icon {
    Icon::new(&[Line("m15 14 5-5-5-5"), Line("M4 20v-7a4 4 0 0 1 4-4h12")])
}
