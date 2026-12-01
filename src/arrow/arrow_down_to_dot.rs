use crate::{Icon, Layer::*};

pub fn arrow_down_to_dot() -> Icon {
    Icon::new(&[
        Line("M12 2v14"),
        Line("m19 9-7 7-7-7"),
        Line("M11 21a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
