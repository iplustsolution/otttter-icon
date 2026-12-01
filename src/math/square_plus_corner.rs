use crate::{Icon, Layer::*};

pub fn square_plus_corner() -> Icon {
    Icon::new(&[
        Line("M12.354 21H5a2 2 0 01-2-2V5a2 2 0 012-2h14a2 2 0 012 2v7.354"),
        Line("M15 18h6"),
        Line("M18 15v6"),
    ])
}
