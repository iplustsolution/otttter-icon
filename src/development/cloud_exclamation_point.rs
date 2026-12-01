use crate::{Icon, Layer::*};

pub fn cloud_exclamation_point() -> Icon {
    Icon::new(&[
        Line("M12 12v4"),
        Line("M12 20h.01"),
        Line("M8.128 16.949A7 7 0 1 1 15.71 8h1.79a1 1 0 0 1 0 9h-1.642"),
    ])
}
