use crate::{Icon, Layer::*};

pub fn equal_not() -> Icon {
    Icon::new(&[Line("M5 9L19 9"), Line("M5 15L19 15"), Line("M19 5L5 19")])
}
