use crate::{Icon, Layer::*};

pub fn currency() -> Icon {
    Icon::new(&[
        Shadow("M5.28 22.3A6.72 0.6 0 1 1 18.72 22.3A6.72 0.6 0 1 1 5.28 22.3Z"),
        Body("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Highlight("M7.738 10.478A2.3 1.265 -40 1 1 11.262 7.522A2.3 1.265 -40 1 1 7.738 10.478Z"),
        Line("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Line("M3 3L6 6"),
        Line("M21 3L18 6"),
        Line("M3 21L6 18"),
        Line("M21 21L18 18"),
    ])
}
