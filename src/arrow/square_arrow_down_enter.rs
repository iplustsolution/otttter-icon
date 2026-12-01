use crate::{Icon, Layer::*};

pub fn square_arrow_down_enter() -> Icon {
    Icon::new(&[
        Line("M12 3v10"),
        Line("M16 3h3a2 2 0 012 2v14a2 2 0 01-2 2H5a2 2 0 01-2-2V5a2 2 0 012-2h3"),
        Line("m8 9 4 4 4-4"),
    ])
}
