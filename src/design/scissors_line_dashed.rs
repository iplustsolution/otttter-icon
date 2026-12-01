use crate::{Icon, Layer::*};

pub fn scissors_line_dashed() -> Icon {
    Icon::new(&[
        Shadow("M1 19.3A3 0.6 0 1 1 7 19.3A3 0.6 0 1 1 1 19.3Z"),
        Body("M2 8a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Body("M2 16a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M5.42 9.42 8 12"),
        Line("M2 8a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("m14 6-8.58 8.58"),
        Line("M2 16a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M10.8 14.8 14 18"),
        Line("M16 12h-2"),
        Line("M22 12h-2"),
    ])
}
