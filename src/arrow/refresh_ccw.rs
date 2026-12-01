use crate::{Icon, Layer::*};

pub fn refresh_ccw() -> Icon {
    Icon::new(&[
        Line("M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"),
        Line("M3 3v5h5"),
        Line("M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16"),
        Line("M16 16h5v5"),
    ])
}
