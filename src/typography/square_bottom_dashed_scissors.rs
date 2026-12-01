use crate::{Icon, Layer::*};

pub fn square_bottom_dashed_scissors() -> Icon {
    Icon::new(&[
        Line("M14 21h1"),
        Line("m17 17-2.18-2.18"),
        Line("M5 21a2 2 0 01-2-2V5a2 2 0 012-2h14a2 2 0 012 2v14a2 2 0 01-2 2"),
        Line("M9 21h1"),
        Line("M9.56 14.44 17 7"),
        Line("M9.56 9.56 12 12"),
        Line("M7 15.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0Z"),
        Line("M7 8.5a1.5 1.5 0 1 0 3 0a1.5 1.5 0 1 0 -3 0Z"),
    ])
}
