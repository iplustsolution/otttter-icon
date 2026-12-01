use crate::{Icon, Layer::*};

pub fn spline() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M17 5a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Body("M3 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M17 5a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M3 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M5 17A12 12 0 0 1 17 5"),
    ])
}
