use crate::{Icon, Layer::*};

pub fn locate() -> Icon {
    Icon::new(&[
        Shadow("M6.12 23.1A5.88 0.6 0 1 1 17.88 23.1A5.88 0.6 0 1 1 6.12 23.1Z"),
        Body("M5 12a7 7 0 1 0 14 0a7 7 0 1 0 -14 0Z"),
        Highlight("M8.294 10.74A2.04 1.122 -40 1 1 11.42 8.117A2.04 1.122 -40 1 1 8.294 10.74Z"),
        Line("M2 12L5 12"),
        Line("M19 12L22 12"),
        Line("M12 2L12 5"),
        Line("M12 19L12 22"),
        Line("M5 12a7 7 0 1 0 14 0a7 7 0 1 0 -14 0Z"),
    ])
}
