use crate::{Icon, Layer::*};

pub fn circle_arrow_left() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M6.381 9.621A2.3 1.265 -40 1 1 9.905 6.664A2.3 1.265 -40 1 1 6.381 9.621Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("m12 8-4 4 4 4"),
        Line("M16 12H8"),
    ])
}
