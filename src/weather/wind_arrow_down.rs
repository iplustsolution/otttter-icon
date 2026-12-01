use crate::{Icon, Layer::*};

pub fn wind_arrow_down() -> Icon {
    Icon::new(&[
        Line("M11 3v6"),
        Line("M12.8 20.6A2 2 0 1014 17H2"),
        Line("M17.5 9a2.5 2.5 0 112 4H2"),
        Line("m8 6 3 3 3-3"),
    ])
}
