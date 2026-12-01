use crate::{Icon, Layer::*};

pub fn scan_qr_code() -> Icon {
    Icon::new(&[
        Shadow("M6.5 22.3A3 0.6 0 1 1 12.5 22.3A3 0.6 0 1 1 6.5 22.3Z"),
        Body("M8 7h3a1 1 0 0 1 1 1v3a1 1 0 0 1 -1 1h-3a1 1 0 0 1 -1 -1v-3a1 1 0 0 1 1 -1Z"),
        Highlight("M8.382 9.543A0.9 0.495 -40 1 1 9.761 8.386A0.9 0.495 -40 1 1 8.382 9.543Z"),
        Line("M17 12v4a1 1 0 0 1-1 1h-4"),
        Line("M17 3h2a2 2 0 0 1 2 2v2"),
        Line("M17 8V7"),
        Line("M21 17v2a2 2 0 0 1-2 2h-2"),
        Line("M3 7V5a2 2 0 0 1 2-2h2"),
        Line("M7 17h.01"),
        Line("M7 21H5a2 2 0 0 1-2-2v-2"),
        Line("M8 7h3a1 1 0 0 1 1 1v3a1 1 0 0 1 -1 1h-3a1 1 0 0 1 -1 -1v-3a1 1 0 0 1 1 -1Z"),
    ])
}
