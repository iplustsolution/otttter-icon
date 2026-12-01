use crate::{Icon, Layer::*};

pub fn clef_bass() -> Icon {
    Icon::new(&[
        Shadow("M4 22.3A3 0.6 0 1 1 10 22.3A3 0.6 0 1 1 4 22.3Z"),
        Body("M5 8a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M19 11h.01"),
        Line("M19 6h.01"),
        Line("M5 8c0-4 4-4 4-4 6 0 6 6 6 6 0 7-10 11-10 11"),
        Line("M5 8a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
