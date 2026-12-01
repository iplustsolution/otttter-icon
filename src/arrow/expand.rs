use crate::{Icon, Layer::*};

pub fn expand() -> Icon {
    Icon::new(&[
        Line("m15 15 6 6"),
        Line("m15 9 6-6"),
        Line("M21 16v5h-5"),
        Line("M21 8V3h-5"),
        Line("M3 16v5h5"),
        Line("m3 21 6-6"),
        Line("M3 8V3h5"),
        Line("M9 9 3 3"),
    ])
}
