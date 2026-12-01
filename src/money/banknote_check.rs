use crate::{Icon, Layer::*};

pub fn banknote_check() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M11.748 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4.875"),
        Line("m16 19 2 2 4-4"),
        Line("M18 12h.01"),
        Line("M6 12h.01"),
        Line("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
