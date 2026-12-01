use crate::{Icon, Layer::*};

pub fn table_of_contents() -> Icon {
    Icon::new(&[
        Line("M16 5H3"),
        Line("M16 12H3"),
        Line("M16 19H3"),
        Line("M21 5h.01"),
        Line("M21 12h.01"),
        Line("M21 19h.01"),
    ])
}
