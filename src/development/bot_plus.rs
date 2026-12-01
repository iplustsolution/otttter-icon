use crate::{Icon, Layer::*};

pub fn bot_plus() -> Icon {
    Icon::new(&[
        Line("M12 8V4H8"),
        Line("M15 13v2"),
        Line("M19 16v6"),
        Line("M2 14h2"),
        Line("M20 12v-2a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h6"),
        Line("M22 19h-6"),
        Line("M9 13v2"),
    ])
}
