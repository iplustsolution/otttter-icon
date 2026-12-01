use crate::{Icon, Layer::*};

pub fn log_out() -> Icon {
    Icon::new(&[
        Line("m16 17 5-5-5-5"),
        Line("M21 12H9"),
        Line("M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"),
    ])
}
