use crate::{Icon, Layer::*};

pub fn arrow_up_to_line() -> Icon {
    Icon::new(&[Line("M5 3h14"), Line("m18 13-6-6-6 6"), Line("M12 7v14")])
}
