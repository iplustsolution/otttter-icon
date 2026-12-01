use crate::{Icon, Layer::*};

pub fn chart_bell_curve() -> Icon {
    Icon::new(&[
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
        Line("M7 16c3.5 0 2.5-10 6-10s2.5 10 6 10"),
    ])
}
