use crate::{Icon, Layer::*};

pub fn clock_arrow_left() -> Icon {
    Icon::new(&[
        Line("M12 6v6l2.229 1.114"),
        Line("M13.265 21.92a10 10 0 118.565-8.073"),
        Line("M15 18h6"),
        Line("m18 15-3 3 3 3"),
    ])
}
