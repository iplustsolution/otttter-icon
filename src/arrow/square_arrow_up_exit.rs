use crate::{Icon, Layer::*};

pub fn square_arrow_up_exit() -> Icon {
    Icon::new(&[
        Line("M12 13V3"),
        Line("m16 7-4-4-4 4"),
        Line("M6.33 3H5a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2V5a2 2 0 00-2-2h-1.33"),
    ])
}
