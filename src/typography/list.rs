use crate::{Icon, Layer::*};

pub fn list() -> Icon {
    Icon::new(&[
        Line("M3 5h.01"),
        Line("M3 12h.01"),
        Line("M3 19h.01"),
        Line("M8 5h13"),
        Line("M8 12h13"),
        Line("M8 19h13"),
    ])
}
