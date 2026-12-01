use crate::{Icon, Layer::*};

pub fn align_center_vertical() -> Icon {
    Icon::new(&[
        Line("M12 2v20"),
        Line("M8 10H4a2 2 0 0 1-2-2V6c0-1.1.9-2 2-2h4"),
        Line("M16 10h4a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2h-4"),
        Line("M8 20H7a2 2 0 0 1-2-2v-2c0-1.1.9-2 2-2h1"),
        Line("M16 14h1a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2h-1"),
    ])
}
