use crate::{Icon, Layer::*};

pub fn switch_camera() -> Icon {
    Icon::new(&[
        Shadow("M9 23.1A3 0.6 0 1 1 15 23.1A3 0.6 0 1 1 9 23.1Z"),
        Body("M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M10.596 11.721A0.9 0.495 -40 1 1 11.975 10.564A0.9 0.495 -40 1 1 10.596 11.721Z",
        ),
        Line("M11 19H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h5"),
        Line("M13 5h7a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-5"),
        Line("M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Line("m18 22-3-3 3-3"),
        Line("m6 2 3 3-3 3"),
    ])
}
