use crate::{Icon, Layer::*};

pub fn circle_person_arms_spread() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M6.381 8.336A2.3 1.265 -40 1 1 9.905 5.379A2.3 1.265 -40 1 1 6.381 8.336Z"),
        Line("m15 17-3-3"),
        Line("M8 10s2 1 4 1 4-1 4-1"),
        Line("m9 17 3-3v-3"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M11.5 7a0.5 0.5 0 1 0 1 0a0.5 0.5 0 1 0 -1 0Z"),
    ])
}
