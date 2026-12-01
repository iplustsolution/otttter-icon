use crate::{Icon, Layer::*};

pub fn list_indent_increase() -> Icon {
    Icon::new(&[
        Line("M21 5H11"),
        Line("M21 12H11"),
        Line("M21 19H11"),
        Line("m3 8 4 4-4 4"),
    ])
}
