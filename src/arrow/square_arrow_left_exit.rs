use crate::{Icon, Layer::*};

pub fn square_arrow_left_exit() -> Icon {
    Icon::new(&[
        Line("M13 12H3"),
        Line("M3 17.67V19a2 2 0 002 2h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v1.33"),
        Line("m7 8-4 4 4 4"),
    ])
}
