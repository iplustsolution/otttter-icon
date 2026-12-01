use crate::{Icon, Layer::*};

pub fn corner_right_up() -> Icon {
    Icon::new(&[Line("m10 9 5-5 5 5"), Line("M4 20h7a4 4 0 0 0 4-4V4")])
}
