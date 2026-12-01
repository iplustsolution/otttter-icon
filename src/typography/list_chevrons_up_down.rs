use crate::{Icon, Layer::*};

pub fn list_chevrons_up_down() -> Icon {
    Icon::new(&[
        Line("M3 5h8"),
        Line("M3 12h8"),
        Line("M3 19h8"),
        Line("m15 8 3-3 3 3"),
        Line("m15 16 3 3 3-3"),
    ])
}
