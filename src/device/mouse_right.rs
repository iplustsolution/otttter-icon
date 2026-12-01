use crate::{Icon, Layer::*};

pub fn mouse_right() -> Icon {
    Icon::new(&[
        Shadow("M14 23.1A3 0.6 0 1 1 20 23.1A3 0.6 0 1 1 14 23.1Z"),
        Body("M15 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M12 7.318V10"),
        Line("M19 10v5a7 7 0 0 1-14 0V9c0-3.527 2.608-6.515 6-7"),
        Line("M15 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
