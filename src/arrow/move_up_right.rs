use crate::{Icon, Layer::*};

pub fn move_up_right() -> Icon {
    Icon::new(&[Line("M13 5H19V11"), Line("M19 5L5 19")])
}
