use crate::{Icon, Layer::*};

pub fn arrow_up_from_line() -> Icon {
    Icon::new(&[Line("m18 9-6-6-6 6"), Line("M12 3v14"), Line("M5 21h14")])
}
