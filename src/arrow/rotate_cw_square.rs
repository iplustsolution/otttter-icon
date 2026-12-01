use crate::{Icon, Layer::*};

pub fn rotate_cw_square() -> Icon {
    Icon::new(&[
        Line("M12 5H6a2 2 0 0 0-2 2v3"),
        Line("m9 8 3-3-3-3"),
        Line("M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2"),
    ])
}
