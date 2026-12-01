use crate::{Icon, Layer::*};

pub fn line_dot_left_horizontal() -> Icon {
    Icon::new(&[
        Shadow("M3 16.3A3 0.6 0 1 1 9 16.3A3 0.6 0 1 1 3 16.3Z"),
        Body("M3 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M4.596 11.721A0.9 0.495 -40 1 1 5.975 10.564A0.9 0.495 -40 1 1 4.596 11.721Z"),
        Line("M9 12h12"),
        Line("M3 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
