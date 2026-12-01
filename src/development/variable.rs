use crate::{Icon, Layer::*};

pub fn variable() -> Icon {
    Icon::new(&[
        Line("M8 21s-4-3-4-9 4-9 4-9"),
        Line("M16 3s4 3 4 9-4 9-4 9"),
        Line("M15 9L9 15"),
        Line("M9 9L15 15"),
    ])
}
