use crate::{Icon, Layer::*};

pub fn route_arrow_right() -> Icon {
    Icon::new(&[
        Shadow("M3 23.1A3 0.6 0 1 1 9 23.1A3 0.6 0 1 1 3 23.1Z"),
        Body("M3 5a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M4.596 4.721A0.9 0.495 -40 1 1 5.975 3.564A0.9 0.495 -40 1 1 4.596 4.721Z"),
        Line("m18 22 3-3-3-3"),
        Line("M9 5h8.5a1 1 0 010 7h-11a1 1 0 000 7H21"),
        Line("M3 5a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
