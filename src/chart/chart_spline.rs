use crate::{Icon, Layer::*};

pub fn chart_spline() -> Icon {
    Icon::new(&[
        Line("M3 3v16a2 2 0 0 0 2 2h16"),
        Line("M7 16c.5-2 1.5-7 4-7 2 0 2 3 4 3 2.5 0 4.5-5 5-7"),
    ])
}
