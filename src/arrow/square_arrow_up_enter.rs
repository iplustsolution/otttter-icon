use crate::{Icon, Layer::*};

pub fn square_arrow_up_enter() -> Icon {
    Icon::new(&[
        Line("M12 21V11"),
        Line("m16 15-4-4-4 4"),
        Line("M8 21H5a2 2 0 01-2-2V5a2 2 0 012-2h14a2 2 0 012 2v14a2 2 0 01-2 2h-3"),
    ])
}
