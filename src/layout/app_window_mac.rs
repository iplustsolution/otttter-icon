use crate::{Icon, Layer::*};

pub fn app_window_mac() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
        Highlight("M7.024 12.478A2.3 1.265 -40 1 1 10.548 9.522A2.3 1.265 -40 1 1 7.024 12.478Z"),
        Line("M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
        Line("M6 8h.01"),
        Line("M10 8h.01"),
        Line("M14 8h.01"),
    ])
}
