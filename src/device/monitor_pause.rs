use crate::{Icon, Layer::*};

pub fn monitor_pause() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Highlight("M5.294 8.74A2.04 1.122 -40 1 1 8.42 6.117A2.04 1.122 -40 1 1 5.294 8.74Z"),
        Line("M10 13V7"),
        Line("M14 13V7"),
        Line("M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z"),
        Line("M12 17v4"),
        Line("M8 21h8"),
    ])
}
