use crate::{Icon, Layer::*};

pub fn circle_letter_o() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Body("M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Highlight("M5.738 8.336A2.3 1.265 -40 1 1 9.262 5.379A2.3 1.265 -40 1 1 5.738 8.336Z"),
        Line("M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
    ])
}
