use crate::{Icon, Layer::*};

pub fn summary() -> Icon {
    Icon::new(&[
        Line("M15 4H7"),
        Line("m18 16 3 3-3 3"),
        Line("M3 4v13a2 2 0 0 0 2 2h16"),
        Line("M7 14h7"),
        Line("M7 9h12"),
    ])
}
