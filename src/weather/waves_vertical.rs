use crate::{Icon, Layer::*};

pub fn waves_vertical() -> Icon {
    Icon::new(&[
        Line("M12 2q2 2.5 0 5t0 5 0 5 0 5"),
        Line("M19 2q2 2.5 0 5t0 5 0 5 0 5"),
        Line("M5 2q2 2.5 0 5t0 5 0 5 0 5"),
    ])
}
