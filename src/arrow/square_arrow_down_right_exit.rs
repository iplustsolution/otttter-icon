use crate::{Icon, Layer::*};

pub fn square_arrow_down_right_exit() -> Icon {
    Icon::new(&[
        Line("M21 11V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h6"),
        Line("m21 21-9-9"),
        Line("M21 15v6h-6"),
    ])
}
