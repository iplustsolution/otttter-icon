use crate::{Icon, Layer::*};

pub fn tally_5() -> Icon {
    Icon::new(&[
        Line("M4 4v16"),
        Line("M9 4v16"),
        Line("M14 4v16"),
        Line("M19 4v16"),
        Line("M22 6 2 18"),
    ])
}
