use crate::{Icon, Layer::*};

pub fn database_zap() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M3 5a9 3 0 1 0 18 0a9 3 0 1 0 -18 0Z"),
        Highlight("M8.453 4.721A0.9 0.495 -40 1 1 9.832 3.564A0.9 0.495 -40 1 1 8.453 4.721Z"),
        Line("M3 5a9 3 0 1 0 18 0a9 3 0 1 0 -18 0Z"),
        Line("M3 5V19A9 3 0 0 0 15 21.84"),
        Line("M21 5V8"),
        Line("M21 12L18 17H22L19 22"),
        Line("M3 12A9 3 0 0 0 14.59 14.87"),
    ])
}
