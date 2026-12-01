use crate::{Icon, Layer::*};

pub fn wifi_low() -> Icon {
    Icon::new(&[Line("M12 20h.01"), Line("M8.5 16.429a5 5 0 0 1 7 0")])
}
