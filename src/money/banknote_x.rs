use crate::{Icon, Layer::*};

pub fn banknote_x() -> Icon {
    Icon::new(&[
        Shadow("M9 23.1A3 0.6 0 1 1 15 23.1A3 0.6 0 1 1 9 23.1Z"),
        Body("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M13 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5"),
        Line("m17 17 5 5"),
        Line("M18 12h.01"),
        Line("m22 17-5 5"),
        Line("M6 12h.01"),
        Line("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
