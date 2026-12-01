use crate::{Icon, Layer::*};

pub fn heading_2() -> Icon {
    Icon::new(&[
        Line("M4 12h8"),
        Line("M4 18V6"),
        Line("M12 18V6"),
        Line("M21 18h-4c0-4 4-3 4-6 0-1.5-2-2.5-4-1"),
    ])
}
