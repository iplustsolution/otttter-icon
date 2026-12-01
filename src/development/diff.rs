use crate::{Icon, Layer::*};

pub fn diff() -> Icon {
    Icon::new(&[Line("M12 3v14"), Line("M5 10h14"), Line("M5 21h14")])
}
