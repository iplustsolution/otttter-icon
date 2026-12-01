use crate::{Icon, Layer::*};

pub fn text_quote() -> Icon {
    Icon::new(&[
        Line("M17 5H3"),
        Line("M21 12H8"),
        Line("M21 19H8"),
        Line("M3 12v7"),
    ])
}
