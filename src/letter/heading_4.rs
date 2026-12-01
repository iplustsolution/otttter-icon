use crate::{Icon, Layer::*};

pub fn heading_4() -> Icon {
    Icon::new(&[
        Line("M12 18V6"),
        Line("M17 10v3a1 1 0 0 0 1 1h3"),
        Line("M21 10v8"),
        Line("M4 12h8"),
        Line("M4 18V6"),
    ])
}
