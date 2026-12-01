use crate::{Icon, Layer::*};

pub fn list_ordered() -> Icon {
    Icon::new(&[
        Line("M11 5h10"),
        Line("M11 12h10"),
        Line("M11 19h10"),
        Line("M4 4h1v5"),
        Line("M4 9h2"),
        Line("M6.5 20H3.4c0-1 2.6-1.925 2.6-3.5a1.5 1.5 0 0 0-2.6-1.02"),
    ])
}
