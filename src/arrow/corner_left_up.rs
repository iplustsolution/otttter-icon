use crate::{Icon, Layer::*};

pub fn corner_left_up() -> Icon {
    Icon::new(&[Line("M14 9 9 4 4 9"), Line("M20 20h-7a4 4 0 0 1-4-4V4")])
}
