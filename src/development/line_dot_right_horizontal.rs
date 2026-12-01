use crate::{Icon, Layer::*};

pub fn line_dot_right_horizontal() -> Icon {
    Icon::new(&[
        Shadow("M15 16.3A3 0.6 0 1 1 21 16.3A3 0.6 0 1 1 15 16.3Z"),
        Body("M15 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M16.596 11.721A0.9 0.495 -40 1 1 17.975 10.564A0.9 0.495 -40 1 1 16.596 11.721Z",
        ),
        Line("M 3 12 L 15 12"),
        Line("M15 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
