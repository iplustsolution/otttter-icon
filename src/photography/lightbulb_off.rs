use crate::{Icon, Layer::*};

pub fn lightbulb_off() -> Icon {
    Icon::new(&[
        Line("M16.8 11.2c.8-.9 1.2-2 1.2-3.2a6 6 0 0 0-9.3-5"),
        Line("m2 2 20 20"),
        Line("M6.3 6.3a4.67 4.67 0 0 0 1.2 5.2c.7.7 1.3 1.5 1.5 2.5"),
        Line("M9 18h6"),
        Line("M10 22h4"),
    ])
}
