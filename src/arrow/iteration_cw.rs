use crate::{Icon, Layer::*};

pub fn iteration_cw() -> Icon {
    Icon::new(&[Line("M4 10a8 8 0 1 1 8 8H4"), Line("m8 22-4-4 4-4")])
}
