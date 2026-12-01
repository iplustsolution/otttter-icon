use crate::{Icon, Layer::*};

pub fn wand() -> Icon {
    Icon::new(&[
        Line("M15 4V2"),
        Line("M15 16v-2"),
        Line("M8 9h2"),
        Line("M20 9h2"),
        Line("M17.8 11.8 19 13"),
        Line("M15 9h.01"),
        Line("M17.8 6.2 19 5"),
        Line("m3 21 9-9"),
        Line("M12.2 6.2 11 5"),
    ])
}
