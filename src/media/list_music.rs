use crate::{Icon, Layer::*};

pub fn list_music() -> Icon {
    Icon::new(&[
        Shadow("M15 20.3A3 0.6 0 1 1 21 20.3A3 0.6 0 1 1 15 20.3Z"),
        Body("M15 16a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M16.596 15.721A0.9 0.495 -40 1 1 17.975 14.564A0.9 0.495 -40 1 1 16.596 15.721Z",
        ),
        Line("M16 5H3"),
        Line("M11 12H3"),
        Line("M11 19H3"),
        Line("M21 16V5"),
        Line("M15 16a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
