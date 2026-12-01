use crate::{Icon, Layer::*};

pub fn server_nas() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
        Highlight("M5.095 8.978A2.3 1.265 -40 1 1 8.619 6.022A2.3 1.265 -40 1 1 5.095 8.978Z"),
        Line("M10 16V8"),
        Line("M14 16V8"),
        Line("M18 16V8"),
        Line("M6 12h.01"),
        Line("M6 16h.01"),
        Line("M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
    ])
}
