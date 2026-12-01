use crate::{Icon, Layer::*};

pub fn line_style() -> Icon {
    Icon::new(&[
        Line("M11 5h2"),
        Line("M15 12h6"),
        Line("M19 5h2"),
        Line("M3 12h6"),
        Line("M3 19h18"),
        Line("M3 5h2"),
    ])
}
