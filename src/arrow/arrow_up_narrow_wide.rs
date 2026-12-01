use crate::{Icon, Layer::*};

pub fn arrow_up_narrow_wide() -> Icon {
    Icon::new(&[
        Line("m3 8 4-4 4 4"),
        Line("M7 4v16"),
        Line("M11 12h4"),
        Line("M11 16h7"),
        Line("M11 20h10"),
    ])
}
