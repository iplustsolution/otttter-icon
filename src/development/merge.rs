use crate::{Icon, Layer::*};

pub fn merge() -> Icon {
    Icon::new(&[
        Line("m8 6 4-4 4 4"),
        Line("M12 2v10.3a4 4 0 0 1-1.172 2.872L4 22"),
        Line("m20 22-5-5"),
    ])
}
