use crate::{Icon, Layer::*};

pub fn circle_chevrons_right() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M5.738 7.693A2.3 1.265 -40 1 1 9.262 4.736A2.3 1.265 -40 1 1 5.738 7.693Z"),
        Line("M14 15L17 12L14 9"),
        Line("M8 15L11 12L8 9"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
    ])
}
