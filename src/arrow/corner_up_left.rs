use crate::{Icon, Layer::*};

pub fn corner_up_left() -> Icon {
    Icon::new(&[Line("M20 20v-7a4 4 0 0 0-4-4H4"), Line("M9 14 4 9l5-5")])
}
