use crate::{Icon, Layer::*};

pub fn database_plus() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M3 5a9 3 0 1 0 18 0a9 3 0 1 0 -18 0Z"),
        Highlight("M8.453 4.721A0.9 0.495 -40 1 1 9.832 3.564A0.9 0.495 -40 1 1 8.453 4.721Z"),
        Line("M19 16v6"),
        Line("M21 12.536V5"),
        Line("M22 19h-6"),
        Line("M3 12A9 3 0 0 0 15.1824 14.8061"),
        Line("M3 5V19A9 3 0 0 0 13.318 21.968"),
        Line("M3 5a9 3 0 1 0 18 0a9 3 0 1 0 -18 0Z"),
    ])
}
