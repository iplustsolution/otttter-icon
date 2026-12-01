use crate::{Icon, Layer::*};

pub fn external_link() -> Icon {
    Icon::new(&[
        Line("M15 3h6v6"),
        Line("M10 14 21 3"),
        Line("M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"),
    ])
}
