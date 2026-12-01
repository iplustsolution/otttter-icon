use crate::{Icon, Layer::*};

pub fn rainbow() -> Icon {
    Icon::new(&[
        Line("M22 17a10 10 0 0 0-20 0"),
        Line("M6 17a6 6 0 0 1 12 0"),
        Line("M10 17a2 2 0 0 1 4 0"),
    ])
}
