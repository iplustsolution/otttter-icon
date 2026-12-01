use crate::{Icon, Layer::*};

pub fn move_vertical() -> Icon {
    Icon::new(&[
        Line("M12 2v20"),
        Line("m8 18 4 4 4-4"),
        Line("m8 6 4-4 4 4"),
    ])
}
