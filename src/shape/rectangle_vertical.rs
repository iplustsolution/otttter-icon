use crate::{Icon, Layer::*};

pub fn rectangle_vertical() -> Icon {
    Icon::new(&[
        Shadow("M6.12 23.1A5.88 0.6 0 1 1 17.88 23.1A5.88 0.6 0 1 1 6.12 23.1Z"),
        Body("M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Highlight("M8.294 9.454A2.04 1.122 -40 1 1 11.42 6.832A2.04 1.122 -40 1 1 8.294 9.454Z"),
        Line("M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
    ])
}
