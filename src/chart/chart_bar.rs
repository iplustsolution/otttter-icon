use crate::{Icon, Layer::*};

pub fn chart_bar() -> Icon {
    Icon::new(&[
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
        Line("M7 16h8"),
        Line("M7 11h12"),
        Line("M7 6h3"),
    ])
}
