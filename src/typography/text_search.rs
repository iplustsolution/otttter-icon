use crate::{Icon, Layer::*};

pub fn text_search() -> Icon {
    Icon::new(&[
        Shadow("M14 20.3A3 0.6 0 1 1 20 20.3A3 0.6 0 1 1 14 20.3Z"),
        Body("M14 15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M15.596 14.721A0.9 0.495 -40 1 1 16.975 13.564A0.9 0.495 -40 1 1 15.596 14.721Z",
        ),
        Line("M21 5H3"),
        Line("M10 12H3"),
        Line("M10 19H3"),
        Line("M14 15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Line("m21 19-1.9-1.9"),
    ])
}
