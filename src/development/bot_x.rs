use crate::{Icon, Layer::*};

pub fn bot_x() -> Icon {
    Icon::new(&[
        Line("M12 8V4H8"),
        Line("M15 13v1.5"),
        Line("m18 17 4 4"),
        Line("M2 14h2"),
        Line("M20 13.5V10a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h8"),
        Line("m22 17-4 4"),
        Line("M9 13v2"),
    ])
}
