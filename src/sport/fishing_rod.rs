use crate::{Icon, Layer::*};

pub fn fishing_rod() -> Icon {
    Icon::new(&[
        Shadow("M15 23.1A3 0.6 0 1 1 21 23.1A3 0.6 0 1 1 15 23.1Z"),
        Body("M16 18a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M4 11h1"),
        Line("M8 15a2 2 0 0 1-4 0V3a1 1 0 0 1 1-1h.5C14 2 20 9 20 18v4"),
        Line("M16 18a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
