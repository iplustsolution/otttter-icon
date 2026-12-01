use crate::{Icon, Layer::*};

pub fn circle_letter_k() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M4.452 8.978A2.3 1.265 -40 1 1 7.976 6.022A2.3 1.265 -40 1 1 4.452 8.978Z"),
        Line("M9 16V8"),
        Line("m11 12 4 4"),
        Line("m15 8-6 6"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
    ])
}
