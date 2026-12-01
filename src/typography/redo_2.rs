use crate::{Icon, Layer::*};

pub fn redo_2() -> Icon {
    Icon::new(&[
        Line("m15 14 5-5-5-5"),
        Line("M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13"),
    ])
}
