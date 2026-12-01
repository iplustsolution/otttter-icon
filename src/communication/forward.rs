use crate::{Icon, Layer::*};

pub fn forward() -> Icon {
    Icon::new(&[Line("m15 17 5-5-5-5"), Line("M4 18v-2a4 4 0 0 1 4-4h12")])
}
