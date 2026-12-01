use crate::{Icon, Layer::*};

pub fn scan_search() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M10.596 11.721A0.9 0.495 -40 1 1 11.975 10.564A0.9 0.495 -40 1 1 10.596 11.721Z",
        ),
        Line("M3 7V5a2 2 0 0 1 2-2h2"),
        Line("M17 3h2a2 2 0 0 1 2 2v2"),
        Line("M21 17v2a2 2 0 0 1-2 2h-2"),
        Line("M7 21H5a2 2 0 0 1-2-2v-2"),
        Line("M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Line("m16 16-1.9-1.9"),
    ])
}
