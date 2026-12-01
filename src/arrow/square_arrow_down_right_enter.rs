use crate::{Icon, Layer::*};

pub fn square_arrow_down_right_enter() -> Icon {
    Icon::new(&[
        Line("M13 7v6H7"),
        Line("m4 4 9 9"),
        Line("M8.67 3H19a2 2 0 012 2v14a2 2 0 01-2 2H5a2 2 0 01-2-2V8.67"),
    ])
}
