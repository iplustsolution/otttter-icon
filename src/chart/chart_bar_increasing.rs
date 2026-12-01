use crate::{Icon, Layer::*};

pub fn chart_bar_increasing() -> Icon {
    Icon::new(&[
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
        Line("M7 11h8"),
        Line("M7 16h12"),
        Line("M7 6h3"),
    ])
}
