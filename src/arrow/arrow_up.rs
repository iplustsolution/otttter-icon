use crate::{Icon, Layer::*};

pub fn arrow_up() -> Icon {
    Icon::new(&[Line("m5 12 7-7 7 7"), Line("M12 19V5")])
}
