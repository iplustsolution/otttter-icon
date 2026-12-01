use crate::{Icon, Layer::*};

pub fn square_dashed_search() -> Icon {
    Icon::new(&[
        Shadow("M14 22.3A3 0.6 0 1 1 20 22.3A3 0.6 0 1 1 14 22.3Z"),
        Body("M14 17a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M15.596 16.721A0.9 0.495 -40 1 1 16.975 15.564A0.9 0.495 -40 1 1 15.596 16.721Z",
        ),
        Line("M14 3h1"),
        Line("M19 3a2 2 0 012 2"),
        Line("m21 21-1.875-1.875"),
        Line("M21 9v1"),
        Line("M3 14v1"),
        Line("M3 9v1"),
        Line("M5 21a2 2 0 01-2-2"),
        Line("M5 3a2 2 0 00-2 2"),
        Line("M9 21h1"),
        Line("M9 3h1"),
        Line("M14 17a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
