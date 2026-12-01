use crate::{Icon, Layer::*};

pub fn parentheses() -> Icon {
    Icon::new(&[
        Line("M8 21s-4-3-4-9 4-9 4-9"),
        Line("M16 3s4 3 4 9-4 9-4 9"),
    ])
}
