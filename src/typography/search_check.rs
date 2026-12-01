use crate::{Icon, Layer::*};

pub fn search_check() -> Icon {
    Icon::new(&[
        Shadow("M4.28 22.3A6.72 0.6 0 1 1 17.72 22.3A6.72 0.6 0 1 1 4.28 22.3Z"),
        Body("M3 11a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Highlight("M6.238 9.478A2.3 1.265 -40 1 1 9.762 6.522A2.3 1.265 -40 1 1 6.238 9.478Z"),
        Line("m8 11 2 2 4-4"),
        Line("M3 11a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Line("m21 21-4.3-4.3"),
    ])
}
