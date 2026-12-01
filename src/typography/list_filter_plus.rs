use crate::{Icon, Layer::*};

pub fn list_filter_plus() -> Icon {
    Icon::new(&[
        Line("M12 5H2"),
        Line("M6 12h12"),
        Line("M9 19h6"),
        Line("M16 5h6"),
        Line("M19 8V2"),
    ])
}
