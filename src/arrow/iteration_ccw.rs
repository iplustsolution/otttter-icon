use crate::{Icon, Layer::*};

pub fn iteration_ccw() -> Icon {
    Icon::new(&[Line("m16 14 4 4-4 4"), Line("M20 10a8 8 0 1 0-8 8h8")])
}
