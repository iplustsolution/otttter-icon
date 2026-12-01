use crate::{Icon, Layer::*};

pub fn strikethrough() -> Icon {
    Icon::new(&[
        Line("M16 4H9a3 3 0 0 0-2.83 4"),
        Line("M14 12a4 4 0 0 1 0 8H6"),
        Line("M4 12L20 12"),
    ])
}
