use crate::{Icon, Layer::*};

pub fn text_wrap() -> Icon {
    Icon::new(&[
        Line("m16 16-3 3 3 3"),
        Line("M3 12h14.5a1 1 0 0 1 0 7H13"),
        Line("M3 19h6"),
        Line("M3 5h18"),
    ])
}
