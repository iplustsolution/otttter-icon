use crate::{Icon, Layer::*};

pub fn clock_plus() -> Icon {
    Icon::new(&[
        Line("M12 6v6l3.644 1.822"),
        Line("M16 19h6"),
        Line("M19 16v6"),
        Line("M21.92 13.267a10 10 0 1 0-8.653 8.653"),
    ])
}
