use crate::{Icon, Layer::*};

pub fn microchip() -> Icon {
    Icon::new(&[
        Shadow("M6.96 23.1A5.04 0.6 0 1 1 17.04 23.1A5.04 0.6 0 1 1 6.96 23.1Z"),
        Body("M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Highlight("M7.483 11.164A1.7 0.935 -40 1 1 10.088 8.979A1.7 0.935 -40 1 1 7.483 11.164Z"),
        Line("M10 12h4"),
        Line("M10 17h4"),
        Line("M10 7h4"),
        Line("M18 12h2"),
        Line("M18 18h2"),
        Line("M18 6h2"),
        Line("M4 12h2"),
        Line("M4 18h2"),
        Line("M4 6h2"),
        Line("M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
    ])
}
