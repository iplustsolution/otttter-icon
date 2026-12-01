use crate::{Icon, Layer::*};

pub fn info() -> Icon {
    Icon::new(&[
        Line("M2.6 12a9.4 9.4 0 1 0 18.8 0a9.4 9.4 0 1 0 -18.8 0Z"),
        Line("M12 16.2v-4.6"),
        Dot("M10.8 8a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0 -2.4 0Z"),
    ])
}
