use crate::{Icon, Layer::*};

pub fn refresh_cw() -> Icon {
    Icon::new(&[
        Line("M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"),
        Line("M21 3v5h-5"),
        Line("M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"),
        Line("M8 16H3v5"),
    ])
}
