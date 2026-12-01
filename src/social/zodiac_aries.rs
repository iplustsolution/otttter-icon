use crate::{Icon, Layer::*};

pub fn zodiac_aries() -> Icon {
    Icon::new(&[
        Line("M12 7.5a4.5 4.5 0 1 1 5 4.5"),
        Line("M7 12a4.5 4.5 0 1 1 5-4.5V21"),
    ])
}
