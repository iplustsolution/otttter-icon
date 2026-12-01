use crate::{Icon, Layer::*};

pub fn square_arrow_down_exit() -> Icon {
    Icon::new(&[
        Line("M12 11v10"),
        Line("M17.67 21H19a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v14a2 2 0 002 2h1.33"),
        Line("m8 17 4 4 4-4"),
    ])
}
