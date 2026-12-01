use crate::{Icon, Layer::*};

pub fn chevrons_left_right_ellipsis() -> Icon {
    Icon::new(&[
        Line("M12 12h.01"),
        Line("M16 12h.01"),
        Line("m17 7 5 5-5 5"),
        Line("m7 7-5 5 5 5"),
        Line("M8 12h.01"),
    ])
}
