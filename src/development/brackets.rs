use crate::{Icon, Layer::*};

pub fn brackets() -> Icon {
    Icon::new(&[
        Line("M16 3h3a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1h-3"),
        Line("M8 21H5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h3"),
    ])
}
