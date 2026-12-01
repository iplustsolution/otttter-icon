use crate::{Icon, Layer::*};

pub fn chart_scatter() -> Icon {
    Icon::new(&[
        Line("M7 7.5a0.5 0.5 0 1 0 1 0a0.5 0.5 0 1 0 -1 0Z"),
        Line("M18 5.5a0.5 0.5 0 1 0 1 0a0.5 0.5 0 1 0 -1 0Z"),
        Line("M11 11.5a0.5 0.5 0 1 0 1 0a0.5 0.5 0 1 0 -1 0Z"),
        Line("M7 16.5a0.5 0.5 0 1 0 1 0a0.5 0.5 0 1 0 -1 0Z"),
        Line("M17 14.5a0.5 0.5 0 1 0 1 0a0.5 0.5 0 1 0 -1 0Z"),
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
    ])
}
