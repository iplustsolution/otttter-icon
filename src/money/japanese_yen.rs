use crate::{Icon, Layer::*};

pub fn japanese_yen() -> Icon {
    Icon::new(&[
        Line("M12 12v8"),
        Line("m6 4 6 8 6-8"),
        Line("M8 13h8"),
        Line("M8 17h8"),
    ])
}
