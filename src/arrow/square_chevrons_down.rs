use crate::{Icon, Layer::*};

pub fn square_chevrons_down() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M4.524 8.907A2.3 1.265 -40 1 1 8.048 5.95A2.3 1.265 -40 1 1 4.524 8.907Z"),
        Line("M9 14L12 17L15 14"),
        Line("M9 8L12 11L15 8"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
    ])
}
