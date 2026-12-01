use crate::{Icon, Layer::*};

pub fn building_complex_plus() -> Icon {
    Icon::new(&[
        Shadow("M1 23.1A3 0.6 0 1 1 7 23.1A3 0.6 0 1 1 1 23.1Z"),
        Body("M6 13.75L6 20L5 21L3.625 21L2.125 19.625L2 17.25L2 11.625L3.375 10.125L5 10L6 11Z"),
        Highlight(
            "M3.319 14.023A0.702 0.386 -40 1 1 4.395 13.12A0.702 0.386 -40 1 1 3.319 14.023Z",
        ),
        Line("M10 12h4"),
        Line("M10 21v-3a2 2 0 013.05-1.702"),
        Line("M10 8h4"),
        Line("M16 19h6"),
        Line("M18 7h2a2 2 0 012 2v4.355"),
        Line("M19 16v6"),
        Line("M6 10H4a2 2 0 00-2 2v7a2 2 0 002 2h8.535"),
        Line("M6 21V5a2 2 0 012-2h8a2 2 0 012 2v7.126"),
    ])
}
