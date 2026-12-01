use crate::{Icon, Layer::*};

pub fn monitor_check() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Highlight("M7.223 8.311A2.04 1.122 -40 1 1 10.348 5.689A2.04 1.122 -40 1 1 7.223 8.311Z"),
        Line("m9 10 2 2 4-4"),
        Line("M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Line("M12 17v4"),
        Line("M8 21h8"),
    ])
}
