use crate::{Icon, Layer::*};

pub fn filter() -> Icon {
    Icon::new(&[
        Line("M4 7h8.5M17.5 7H20M4 17h2.5M11.5 17H20"),
        Line("M12.5 7a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0 -5 0Z"),
        Line("M6.5 17a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0 -5 0Z"),
    ])
}
