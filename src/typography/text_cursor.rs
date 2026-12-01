use crate::{Icon, Layer::*};

pub fn text_cursor() -> Icon {
    Icon::new(&[
        Line("M17 22h-1a4 4 0 0 1-4-4V6a4 4 0 0 1 4-4h1"),
        Line("M7 22h1a4 4 0 0 0 4-4"),
        Line("M7 2h1a4 4 0 0 1 4 4"),
    ])
}
