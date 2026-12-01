use crate::{Icon, Layer::*};

pub fn chart_column() -> Icon {
    Icon::new(&[
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
        Line("M18 17V9"),
        Line("M13 17V5"),
        Line("M8 17v-3"),
    ])
}
