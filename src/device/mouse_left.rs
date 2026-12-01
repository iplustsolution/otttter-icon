use crate::{Icon, Layer::*};

pub fn mouse_left() -> Icon {
    Icon::new(&[
        Shadow("M4 23.1A3 0.6 0 1 1 10 23.1A3 0.6 0 1 1 4 23.1Z"),
        Body("M5 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M12 7.318V10"),
        Line("M5 10v5a7 7 0 0 0 14 0V9c0-3.527-2.608-6.515-6-7"),
        Line("M5 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
