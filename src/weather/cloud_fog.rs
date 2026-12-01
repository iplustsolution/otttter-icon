use crate::{Icon, Layer::*};

pub fn cloud_fog() -> Icon {
    Icon::new(&[
        Line("M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"),
        Line("M16 17H7"),
        Line("M17 21H9"),
    ])
}
