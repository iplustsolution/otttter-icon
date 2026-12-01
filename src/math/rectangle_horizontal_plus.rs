use crate::{Icon, Layer::*};

pub fn rectangle_horizontal_plus() -> Icon {
    Icon::new(&[
        Shadow("M4.5 20.3A7.5 0.6 0 1 1 19.5 20.3A7.5 0.6 0 1 1 4.5 20.3Z"),
        Body("M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Highlight("M7.223 10.311A2.04 1.122 -40 1 1 10.348 7.689A2.04 1.122 -40 1 1 7.223 10.311Z"),
        Line("M 12 9 L 12 15"),
        Line("M 9 12 L 15 12"),
        Line("M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
    ])
}
