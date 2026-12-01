use crate::{Icon, Layer::*};

pub fn message_square_dashed() -> Icon {
    Icon::new(&[
        Line("M14 3h2"),
        Line("M16 19h-2"),
        Line("M2 12v-2"),
        Line("M2 16v5.286a.71.71 0 0 0 1.212.502l1.149-1.149"),
        Line("M20 19a2 2 0 0 0 2-2v-1"),
        Line("M22 10v2"),
        Line("M22 6V5a2 2 0 0 0-2-2"),
        Line("M4 3a2 2 0 0 0-2 2v1"),
        Line("M8 19h2"),
        Line("M8 3h2"),
    ])
}
