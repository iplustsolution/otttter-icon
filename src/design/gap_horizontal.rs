use crate::{Icon, Layer::*};

pub fn gap_horizontal() -> Icon {
    Icon::new(&[
        Line("M12 2v2"),
        Line("M12 8v2"),
        Line("M12 14v2"),
        Line("M12 20v2"),
        Line("M21 3h-3a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h3"),
        Line("M3 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H3"),
    ])
}
