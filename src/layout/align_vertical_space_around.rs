use crate::{Icon, Layer::*};

pub fn align_vertical_space_around() -> Icon {
    Icon::new(&[
        Shadow("M7.8 21.3A4.2 0.6 0 1 1 16.2 21.3A4.2 0.6 0 1 1 7.8 21.3Z"),
        Body("M9 9h6a2 2 0 0 1 2 2v2a2 2 0 0 1 -2 2h-6a2 2 0 0 1 -2 -2v-2a2 2 0 0 1 2 -2Z"),
        Highlight("M9.882 11.721A0.9 0.495 -40 1 1 11.261 10.564A0.9 0.495 -40 1 1 9.882 11.721Z"),
        Line("M9 9h6a2 2 0 0 1 2 2v2a2 2 0 0 1 -2 2h-6a2 2 0 0 1 -2 -2v-2a2 2 0 0 1 2 -2Z"),
        Line("M22 20H2"),
        Line("M22 4H2"),
    ])
}
