use crate::{Icon, Layer::*};

pub fn repeat_2() -> Icon {
    Icon::new(&[
        Line("m2 9 3-3 3 3"),
        Line("M13 18H7a2 2 0 0 1-2-2V6"),
        Line("m22 15-3 3-3-3"),
        Line("M11 6h6a2 2 0 0 1 2 2v10"),
    ])
}
