use crate::{Icon, Layer::*};

pub fn cloud_hail() -> Icon {
    Icon::new(&[
        Line("M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"),
        Line("M16 14v2"),
        Line("M8 14v2"),
        Line("M16 20h.01"),
        Line("M8 20h.01"),
        Line("M12 16v2"),
        Line("M12 22h.01"),
    ])
}
