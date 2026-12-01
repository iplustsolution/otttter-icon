use crate::{Icon, Layer::*};

pub fn lightbulb() -> Icon {
    Icon::new(&[
        Line("M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5"),
        Line("M9 18h6"),
        Line("M10 22h4"),
    ])
}
