use crate::{Icon, Layer::*};

pub fn circle_divide() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M7.024 9.621A2.3 1.265 -40 1 1 10.548 6.664A2.3 1.265 -40 1 1 7.024 9.621Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M8 12L16 12"),
        Line("M12 16L12 16"),
        Line("M12 8L12 8"),
    ])
}
