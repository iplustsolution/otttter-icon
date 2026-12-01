use crate::{Icon, Layer::*};

pub fn circle_chevrons_left() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M5.738 8.978A2.3 1.265 -40 1 1 9.262 6.022A2.3 1.265 -40 1 1 5.738 8.978Z"),
        Line("M10 9L7 12L10 15"),
        Line("M16 9L13 12L16 15"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
    ])
}
