use crate::{Icon, Layer::*};

pub fn microscope() -> Icon {
    Icon::new(&[
        Shadow("M7 23.1A3 0.6 0 1 1 13 23.1A3 0.6 0 1 1 7 23.1Z"),
        Body("M12 3.875L12 5L11 6L9 6L8 5L8 4.125L8 3L9 2L11 2L12 3Z"),
        Body("M9 12a2 2 0 0 1-2-2V6h6v4a2 2 0 0 1-2 2Z"),
        Highlight("M8.596 8.721A0.9 0.495 -40 1 1 9.975 7.564A0.9 0.495 -40 1 1 8.596 8.721Z"),
        Line("M6 18h8"),
        Line("M3 22h18"),
        Line("M14 22a7 7 0 1 0 0-14h-1"),
        Line("M9 14h2"),
        Line("M9 12a2 2 0 0 1-2-2V6h6v4a2 2 0 0 1-2 2Z"),
        Line("M12 6V3a1 1 0 0 0-1-1H9a1 1 0 0 0-1 1v3"),
    ])
}
