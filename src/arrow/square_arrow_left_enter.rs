use crate::{Icon, Layer::*};

pub fn square_arrow_left_enter() -> Icon {
    Icon::new(&[
        Line("m15 8-4 4 4 4"),
        Line("M21 12H11"),
        Line("M21 16v3a2 2 0 01-2 2H5a2 2 0 01-2-2V5a2 2 0 012-2h14a2 2 0 012 2v3"),
    ])
}
