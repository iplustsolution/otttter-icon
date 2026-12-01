use crate::{Icon, Layer::*};

pub fn golf_ball() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M7.024 9.621A2.3 1.265 -40 1 1 10.548 6.664A2.3 1.265 -40 1 1 7.024 9.621Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M10 16h.01"),
        Line("M13 13h.01"),
        Line("M14 17h.01"),
        Line("M16 10h.01"),
        Line("M17 14h.01"),
    ])
}
