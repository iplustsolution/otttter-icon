use crate::{Icon, Layer::*};

pub fn move_horizontal() -> Icon {
    Icon::new(&[
        Line("m18 8 4 4-4 4"),
        Line("M2 12h20"),
        Line("m6 8-4 4 4 4"),
    ])
}
