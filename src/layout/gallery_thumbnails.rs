use crate::{Icon, Layer::*};

pub fn gallery_thumbnails() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Highlight("M7.58 8.74A2.04 1.122 -40 1 1 10.706 6.117A2.04 1.122 -40 1 1 7.58 8.74Z"),
        Line("M5 3h14a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Line("M4 21h1"),
        Line("M9 21h1"),
        Line("M14 21h1"),
        Line("M19 21h1"),
    ])
}
