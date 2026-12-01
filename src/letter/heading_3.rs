use crate::{Icon, Layer::*};

pub fn heading_3() -> Icon {
    Icon::new(&[
        Line("M4 12h8"),
        Line("M4 18V6"),
        Line("M12 18V6"),
        Line("M17.5 10.5c1.7-1 3.5 0 3.5 1.5a2 2 0 0 1-2 2"),
        Line("M17 17.5c2 1.5 4 .3 4-1.5a2 2 0 0 0-2-2"),
    ])
}
