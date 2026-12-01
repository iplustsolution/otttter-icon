use crate::{Icon, Layer::*};

pub fn stethoscope() -> Icon {
    Icon::new(&[
        Shadow("M17 22.3A3 0.6 0 1 1 23 22.3A3 0.6 0 1 1 17 22.3Z"),
        Body("M18 10a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M11 2v2"),
        Line("M5 2v2"),
        Line("M5 3H4a2 2 0 0 0-2 2v4a6 6 0 0 0 12 0V5a2 2 0 0 0-2-2h-1"),
        Line("M8 15a6 6 0 0 0 12 0v-3"),
        Line("M18 10a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
