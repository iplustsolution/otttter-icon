use crate::{Icon, Layer::*};

pub fn scale_3d() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M3 5a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Body("M17 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M5 7v11a1 1 0 0 0 1 1h11"),
        Line("M5.293 18.707 11 13"),
        Line("M17 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M3 5a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
