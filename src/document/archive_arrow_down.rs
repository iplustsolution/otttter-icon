use crate::{Icon, Layer::*};

pub fn archive_arrow_down() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M3 3h18a1 1 0 0 1 1 1v3a1 1 0 0 1 -1 1h-18a1 1 0 0 1 -1 -1v-3a1 1 0 0 1 1 -1Z"),
        Highlight("M8.096 5.543A0.9 0.495 -40 1 1 9.475 4.386A0.9 0.495 -40 1 1 8.096 5.543Z"),
        Line("M12 13v8"),
        Line("M20 8v11a2 2 0 01-2 2h-.343"),
        Line("M4 8v11a2 2 0 002 2h.343"),
        Line("m9 18 3 3 3-3"),
        Line("M3 3h18a1 1 0 0 1 1 1v3a1 1 0 0 1 -1 1h-18a1 1 0 0 1 -1 -1v-3a1 1 0 0 1 1 -1Z"),
    ])
}
