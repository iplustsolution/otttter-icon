use crate::{Icon, Layer::*};

pub fn search_exclamation_point() -> Icon {
    Icon::new(&[
        Shadow("M4.28 22.3A6.72 0.6 0 1 1 17.72 22.3A6.72 0.6 0 1 1 4.28 22.3Z"),
        Body("M3 11a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Highlight("M5.738 9.478A2.3 1.265 -40 1 1 9.262 6.522A2.3 1.265 -40 1 1 5.738 9.478Z"),
        Line("M3 11a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Line("m21 21-4.3-4.3"),
        Line("M11 7v4"),
        Line("M11 15h.01"),
    ])
}
