use crate::{Icon, Layer::*};

pub fn heading_1() -> Icon {
    Icon::new(&[
        Line("M4 12h8"),
        Line("M4 18V6"),
        Line("M12 18V6"),
        Line("m17 12 3-2v8"),
    ])
}
