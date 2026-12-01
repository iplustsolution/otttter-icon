use crate::{Icon, Layer::*};

pub fn signal_low() -> Icon {
    Icon::new(&[Line("M2 20h.01"), Line("M7 20v-4")])
}
