use crate::{Icon, Layer::*};

pub fn credit_card_check() -> Icon {
    Icon::new(&[
        Shadow("M4.5 20.3A7.5 0.6 0 1 1 19.5 20.3A7.5 0.6 0 1 1 4.5 20.3Z"),
        Body("M3.625 5L20.375 5L22 6.625L22 9L21 10L20.375 10L3 10L2 9L2 6.625Z"),
        Highlight("M8.096 7.543A0.9 0.495 -40 1 1 9.475 6.386A0.9 0.495 -40 1 1 8.096 7.543Z"),
        Line("M12.5 19H4a2 2 0 01-2-2V7a2 2 0 012-2h16a2 2 0 012 2v4"),
        Line("M2 10h20"),
        Line("M6 14h2"),
        Line("m16 17 2 2 4-4"),
    ])
}
