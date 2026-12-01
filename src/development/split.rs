use crate::{Icon, Layer::*};

pub fn split() -> Icon {
    Icon::new(&[
        Line("M16 3h5v5"),
        Line("M8 3H3v5"),
        Line("M12 22v-8.3a4 4 0 0 0-1.172-2.872L3 3"),
        Line("m15 9 6-6"),
    ])
}
