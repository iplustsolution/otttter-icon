use crate::{Icon, Layer::*};

pub fn handle_bottom_right() -> Icon {
    Icon::new(&[Line("M21 8 8 21"), Line("m21 15-6 6")])
}
