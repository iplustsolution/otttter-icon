use crate::{Icon, Layer::*};

pub fn locate_fixed() -> Icon {
    Icon::new(&[
        Shadow("M6.12 23.1A5.88 0.6 0 1 1 17.88 23.1A5.88 0.6 0 1 1 6.12 23.1Z"),
        Body("M5 12a7 7 0 1 0 14 0a7 7 0 1 0 -14 0Z"),
        Body("M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M8.478 8.512A1.241 0.683 -40 1 1 10.379 6.916A1.241 0.683 -40 1 1 8.478 8.512Z"),
        Line("M2 12L5 12"),
        Line("M19 12L22 12"),
        Line("M12 2L12 5"),
        Line("M12 19L12 22"),
        Line("M5 12a7 7 0 1 0 14 0a7 7 0 1 0 -14 0Z"),
        Line("M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
