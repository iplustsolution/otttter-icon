use crate::{Icon, Layer::*};

pub fn list_restart() -> Icon {
    Icon::new(&[
        Line("M21 5H3"),
        Line("M7 12H3"),
        Line("M7 19H3"),
        Line("M12 18a5 5 0 0 0 9-3 4.5 4.5 0 0 0-4.5-4.5c-1.33 0-2.54.54-3.41 1.41L11 14"),
        Line("M11 10v4h4"),
    ])
}
