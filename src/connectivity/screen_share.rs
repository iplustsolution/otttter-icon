use crate::{Icon, Layer::*};

pub fn screen_share() -> Icon {
    Icon::new(&[
        Line("M13 3H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-3"),
        Line("M8 21h8"),
        Line("M12 17v4"),
        Line("m17 8 5-5"),
        Line("M17 3h5v5"),
    ])
}
