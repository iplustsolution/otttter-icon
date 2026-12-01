use crate::{Icon, Layer::*};

pub fn notebook_text() -> Icon {
    Icon::new(&[
        Shadow("M5.28 23.1A6.72 0.6 0 1 1 18.72 23.1A6.72 0.6 0 1 1 5.28 23.1Z"),
        Body("M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Highlight("M7.626 6.725A1.794 0.987 -40 1 1 10.374 4.418A1.794 0.987 -40 1 1 7.626 6.725Z"),
        Line("M2 6h4"),
        Line("M2 10h4"),
        Line("M2 14h4"),
        Line("M2 18h4"),
        Line("M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Line("M9.5 8h5"),
        Line("M9.5 12H16"),
        Line("M9.5 16H14"),
    ])
}
