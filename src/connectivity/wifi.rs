use crate::{Icon, Layer::*};

pub fn wifi() -> Icon {
    Icon::new(&[
        Line("M12 20h.01"),
        Line("M2 8.82a15 15 0 0 1 20 0"),
        Line("M5 12.859a10 10 0 0 1 14 0"),
        Line("M8.5 16.429a5 5 0 0 1 7 0"),
    ])
}
