use crate::{Icon, Layer::*};

pub fn swiss_franc() -> Icon {
    Icon::new(&[
        Line("M10 10h7"),
        Line("M10 20V5a1 1 0 011-1h7"),
        Line("M6 16h9"),
    ])
}
