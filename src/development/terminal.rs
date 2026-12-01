use crate::{Icon, Layer::*};

pub fn terminal() -> Icon {
    Icon::new(&[Line("M12 19h8"), Line("m4 17 6-6-6-6")])
}
