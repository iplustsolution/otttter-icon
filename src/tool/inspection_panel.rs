use crate::{Icon, Layer::*};

pub fn inspection_panel() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M7.381 10.05A2.3 1.265 -40 1 1 10.905 7.093A2.3 1.265 -40 1 1 7.381 10.05Z"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M7 7h.01"),
        Line("M17 7h.01"),
        Line("M7 17h.01"),
        Line("M17 17h.01"),
    ])
}
