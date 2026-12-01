use crate::{Icon, Layer::*};

pub fn circle_percent() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M5.738 8.336A2.3 1.265 -40 1 1 9.262 5.379A2.3 1.265 -40 1 1 5.738 8.336Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("m15 9-6 6"),
        Line("M9 9h.01"),
        Line("M15 15h.01"),
    ])
}
