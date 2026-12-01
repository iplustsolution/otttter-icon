use crate::{Icon, Layer::*};

pub fn undo_2() -> Icon {
    Icon::new(&[
        Line("M9 14 4 9l5-5"),
        Line("M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11"),
    ])
}
