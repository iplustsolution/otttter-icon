use crate::{Icon, Layer::*};

pub fn exclamation_mark() -> Icon {
    Icon::new(&[Line("M12 15V4"), Line("M12 20h.01")])
}
