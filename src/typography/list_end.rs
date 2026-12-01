use crate::{Icon, Layer::*};

pub fn list_end() -> Icon {
    Icon::new(&[
        Line("M16 5H3"),
        Line("M16 12H3"),
        Line("M9 19H3"),
        Line("m16 16-3 3 3 3"),
        Line("M21 5v12a2 2 0 0 1-2 2h-6"),
    ])
}
