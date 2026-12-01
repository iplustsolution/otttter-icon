use crate::{Icon, Layer::*};

pub fn credit_card_plus() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M3.625 5L20.375 5L22 6.625L22 9L21 10L20.375 10L3 10L2 9L2 6.625Z"),
        Highlight("M8.096 7.543A0.9 0.495 -40 1 1 9.475 6.386A0.9 0.495 -40 1 1 8.096 7.543Z"),
        Line("M22 11.354V7a2 2 0 00-2-2H4a2 2 0 00-2 2v10a2 2 0 002 2h8.536"),
        Line("M22 10H2"),
        Line("M6 14h2"),
        Line("M16 17h6"),
        Line("M19 14v6"),
    ])
}
