use crate::{Icon, Layer::*};

pub fn heading_6() -> Icon {
    Icon::new(&[
        Shadow("M16 19.3A3 0.6 0 1 1 22 19.3A3 0.6 0 1 1 16 19.3Z"),
        Body("M17 16a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M4 12h8"),
        Line("M4 18V6"),
        Line("M12 18V6"),
        Line("M17 16a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M20 10c-2 2-3 3.5-3 6"),
    ])
}
