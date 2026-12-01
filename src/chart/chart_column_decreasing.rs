use crate::{Icon, Layer::*};

pub fn chart_column_decreasing() -> Icon {
    Icon::new(&[
        Line("M13 17V9"),
        Line("M18 17v-3"),
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
        Line("M8 17V5"),
    ])
}
