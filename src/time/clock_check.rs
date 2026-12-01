use crate::{Icon, Layer::*};

pub fn clock_check() -> Icon {
    Icon::new(&[
        Line("M21.95 13a10 10 0 1 0-8.685 8.92"),
        Line("M12 6v6l4 2"),
        Line("m16 19 2 2 4-4"),
    ])
}
