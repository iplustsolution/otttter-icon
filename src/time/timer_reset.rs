use crate::{Icon, Layer::*};

pub fn timer_reset() -> Icon {
    Icon::new(&[
        Line("M10 2h4"),
        Line("M12 14v-4"),
        Line("M4 13a8 8 0 0 1 8-7 8 8 0 1 1-5.3 14L4 17.6"),
        Line("M9 17H4v5"),
    ])
}
