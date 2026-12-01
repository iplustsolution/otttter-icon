use crate::{Icon, Layer::*};

pub fn rectangle_horizontal() -> Icon {
    Icon::new(&[
        Shadow("M4.5 20.3A7.5 0.6 0 1 1 19.5 20.3A7.5 0.6 0 1 1 4.5 20.3Z"),
        Body("M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Highlight("M7.223 10.74A2.04 1.122 -40 1 1 10.348 8.117A2.04 1.122 -40 1 1 7.223 10.74Z"),
        Line("M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
    ])
}
