use crate::{Icon, Layer::*};

pub fn corner_down_left() -> Icon {
    Icon::new(&[Line("M20 4v7a4 4 0 0 1-4 4H4"), Line("m9 10-5 5 5 5")])
}
