use crate::{Icon, Layer::*};

pub fn gauge() -> Icon {
    Icon::new(&[Line("m12 14 4-4"), Line("M3.34 19a10 10 0 1 1 17.32 0")])
}
