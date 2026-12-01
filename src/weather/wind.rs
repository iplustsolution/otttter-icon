use crate::{Icon, Layer::*};

pub fn wind() -> Icon {
    Icon::new(&[
        Line("M12.8 19.6A2 2 0 1 0 14 16H2"),
        Line("M17.5 8a2.5 2.5 0 1 1 2 4H2"),
        Line("M9.8 4.4A2 2 0 1 1 11 8H2"),
    ])
}
