use crate::{Icon, Layer::*};

pub fn arrow_down() -> Icon {
    Icon::new(&[Line("M12 5v14"), Line("m19 12-7 7-7-7")])
}
