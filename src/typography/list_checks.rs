use crate::{Icon, Layer::*};

pub fn list_checks() -> Icon {
    Icon::new(&[
        Line("M13 5h8"),
        Line("M13 12h8"),
        Line("M13 19h8"),
        Line("m3 17 2 2 4-4"),
        Line("m3 7 2 2 4-4"),
    ])
}
