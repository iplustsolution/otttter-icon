use crate::{Icon, Layer::*};

pub fn square_chevrons_left() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M6.238 8.907A2.3 1.265 -40 1 1 9.762 5.95A2.3 1.265 -40 1 1 6.238 8.907Z"),
        Line("M10 9L7 12L10 15"),
        Line("M16 9L13 12L16 15"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
    ])
}
