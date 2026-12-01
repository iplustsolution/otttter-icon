use crate::{Icon, Layer::*};

pub fn align_horizontal_space_around() -> Icon {
    Icon::new(&[
        Shadow("M9 23.1A3 0.6 0 1 1 15 23.1A3 0.6 0 1 1 9 23.1Z"),
        Body("M11 7h2a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-2a2 2 0 0 1 -2 -2v-6a2 2 0 0 1 2 -2Z"),
        Highlight("M10.596 10.864A0.9 0.495 -40 1 1 11.975 9.707A0.9 0.495 -40 1 1 10.596 10.864Z"),
        Line("M11 7h2a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-2a2 2 0 0 1 -2 -2v-6a2 2 0 0 1 2 -2Z"),
        Line("M4 22V2"),
        Line("M20 22V2"),
    ])
}
