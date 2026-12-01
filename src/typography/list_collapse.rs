use crate::{Icon, Layer::*};

pub fn list_collapse() -> Icon {
    Icon::new(&[
        Line("M10 5h11"),
        Line("M10 12h11"),
        Line("M10 19h11"),
        Line("m3 10 3-3-3-3"),
        Line("m3 20 3-3-3-3"),
    ])
}
