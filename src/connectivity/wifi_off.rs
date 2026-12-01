use crate::{Icon, Layer::*};

pub fn wifi_off() -> Icon {
    Icon::new(&[
        Line("M12 20h.01"),
        Line("M8.5 16.429a5 5 0 0 1 7 0"),
        Line("M5 12.859a10 10 0 0 1 5.17-2.69"),
        Line("M19 12.859a10 10 0 0 0-2.007-1.523"),
        Line("M2 8.82a15 15 0 0 1 4.177-2.643"),
        Line("M22 8.82a15 15 0 0 0-11.288-3.764"),
        Line("m2 2 20 20"),
    ])
}
