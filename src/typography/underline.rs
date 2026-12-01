use crate::{Icon, Layer::*};

pub fn underline() -> Icon {
    Icon::new(&[Line("M6 4v6a6 6 0 0 0 12 0V4"), Line("M4 20L20 20")])
}
