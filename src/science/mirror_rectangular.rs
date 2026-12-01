use crate::{Icon, Layer::*};

pub fn mirror_rectangular() -> Icon {
    Icon::new(&[
        Shadow("M5.28 23.1A6.72 0.6 0 1 1 18.72 23.1A6.72 0.6 0 1 1 5.28 23.1Z"),
        Body("M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Highlight("M5.738 7.05A2.3 1.265 -40 1 1 9.262 4.093A2.3 1.265 -40 1 1 5.738 7.05Z"),
        Line("M11 6 8 9"),
        Line("m16 7-8 8"),
        Line("M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
    ])
}
