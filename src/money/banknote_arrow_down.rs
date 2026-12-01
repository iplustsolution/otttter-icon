use crate::{Icon, Layer::*};

pub fn banknote_arrow_down() -> Icon {
    Icon::new(&[
        Shadow("M9 23.1A3 0.6 0 1 1 15 23.1A3 0.6 0 1 1 9 23.1Z"),
        Body("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M12 18H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5"),
        Line("m16 19 3 3 3-3"),
        Line("M18 12h.01"),
        Line("M19 16v6"),
        Line("M6 12h.01"),
        Line("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
