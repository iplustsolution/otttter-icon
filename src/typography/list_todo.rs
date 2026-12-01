use crate::{Icon, Layer::*};

pub fn list_todo() -> Icon {
    Icon::new(&[
        Shadow("M3 20.3A3 0.6 0 1 1 9 20.3A3 0.6 0 1 1 3 20.3Z"),
        Body("M4 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 1 -1Z"),
        Highlight("M4.596 6.721A0.9 0.495 -40 1 1 5.975 5.564A0.9 0.495 -40 1 1 4.596 6.721Z"),
        Line("M13 5h8"),
        Line("M13 12h8"),
        Line("M13 19h8"),
        Line("m3 17 2 2 4-4"),
        Line("M4 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 1 -1Z"),
    ])
}
