use crate::{Icon, Layer::*};

pub fn circle_equal() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M7.024 8.336A2.3 1.265 -40 1 1 10.548 5.379A2.3 1.265 -40 1 1 7.024 8.336Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M7 10h10"),
        Line("M7 14h10"),
    ])
}
