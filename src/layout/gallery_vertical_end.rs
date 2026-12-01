use crate::{Icon, Layer::*};

pub fn gallery_vertical_end() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M5 10h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Highlight("M7.841 14.95A1.7 0.935 -40 1 1 10.445 12.764A1.7 0.935 -40 1 1 7.841 14.95Z"),
        Line("M7 2h10"),
        Line("M5 6h14"),
        Line("M5 10h14a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
    ])
}
