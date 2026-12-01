use crate::{Icon, Layer::*};

pub fn clef_alto() -> Icon {
    Icon::new(&[
        Line("M10 4v16"),
        Line("M14 4.764a3 3 0 1 1-.152 4.327A4 4 0 0 1 10 12a4 4 0 0 1 3.848 2.909A3 3 0 1 1 14 19.236"),
        Line("M6 4v16"),
    ])
}
