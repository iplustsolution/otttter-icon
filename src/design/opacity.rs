use crate::{Icon, Layer::*};

pub fn opacity() -> Icon {
    Icon::new(&[
        Line("M12 3h.01"),
        Line("M12 9h.01"),
        Line("M15 6h.01"),
        Line("M18 3h.01"),
        Line("M21 6v13a2 2 0 0 1-2 2H6"),
        Line("M3 12h.01"),
        Line("M3 18h.01"),
        Line("M3 6h.01"),
        Line("M6 15h.01"),
        Line("M6 3h.01"),
        Line("M6 9h.01"),
        Line("M9 12h.01"),
        Line("M9 6h.01"),
    ])
}
