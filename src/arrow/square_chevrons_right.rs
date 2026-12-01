use crate::{Icon, Layer::*};

pub fn square_chevrons_right() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M9.667 8.336A2.3 1.265 -40 1 1 13.19 5.379A2.3 1.265 -40 1 1 9.667 8.336Z"),
        Line("M14 15L17 12L14 9"),
        Line("M8 15L11 12L8 9"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
    ])
}
