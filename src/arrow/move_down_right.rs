use crate::{Icon, Layer::*};

pub fn move_down_right() -> Icon {
    Icon::new(&[Line("M19 13V19H13"), Line("M5 5L19 19")])
}
