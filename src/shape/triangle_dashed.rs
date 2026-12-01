use crate::{Icon, Layer::*};

pub fn triangle_dashed() -> Icon {
    Icon::new(&[
        Line("M10.17 4.193a2 2 0 0 1 3.666.013"),
        Line("M14 21h2"),
        Line("m15.874 7.743 1 1.732"),
        Line("m18.849 12.952 1 1.732"),
        Line("M21.824 18.18a2 2 0 0 1-1.835 2.824"),
        Line("M4.024 21a2 2 0 0 1-1.839-2.839"),
        Line("m5.136 12.952-1 1.732"),
        Line("M8 21h2"),
        Line("m8.102 7.743-1 1.732"),
    ])
}
