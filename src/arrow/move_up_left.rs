use crate::{Icon, Layer::*};

pub fn move_up_left() -> Icon {
    Icon::new(&[Line("M5 11V5H11"), Line("M5 5L19 19")])
}
