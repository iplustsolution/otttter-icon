use crate::{Icon, Layer::*};

pub fn logs() -> Icon {
    Icon::new(&[
        Line("M3 5h1"),
        Line("M3 12h1"),
        Line("M3 19h1"),
        Line("M8 5h1"),
        Line("M8 12h1"),
        Line("M8 19h1"),
        Line("M13 5h8"),
        Line("M13 12h8"),
        Line("M13 19h8"),
    ])
}
