use crate::{Icon, Layer::*};

pub fn margin() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M10 9h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 1 -1Z"),
        Highlight(
            "M10.596 11.721A0.9 0.495 -40 1 1 11.975 10.564A0.9 0.495 -40 1 1 10.596 11.721Z",
        ),
        Line("M10 9h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 1 -1Z"),
        Line("M21 6v12"),
        Line("M3 6v12"),
        Line("M6 21h12"),
        Line("M6 3h12"),
    ])
}
