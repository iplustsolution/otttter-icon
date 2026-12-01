use crate::{Icon, Layer::*};

pub fn square_arrow_up_right_exit() -> Icon {
    Icon::new(&[
        Line("M21 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h6"),
        Line("m21 3-9 9"),
        Line("M15 3h6v6"),
    ])
}
