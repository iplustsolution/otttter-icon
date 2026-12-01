use crate::{Icon, Layer::*};

pub fn line_dot_top_vertical() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M9 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M10.596 5.721A0.9 0.495 -40 1 1 11.975 4.564A0.9 0.495 -40 1 1 10.596 5.721Z"),
        Line("M12 9v12"),
        Line("M9 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
