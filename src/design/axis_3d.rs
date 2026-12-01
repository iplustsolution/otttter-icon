use crate::{Icon, Layer::*};

pub fn axis_3d() -> Icon {
    Icon::new(&[
        Line("M13.5 10.5 15 9"),
        Line("M4 4v15a1 1 0 0 0 1 1h15"),
        Line("M4.293 19.707 6 18"),
        Line("m9 15 1.5-1.5"),
    ])
}
