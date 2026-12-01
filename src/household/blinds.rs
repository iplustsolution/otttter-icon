use crate::{Icon, Layer::*};

pub fn blinds() -> Icon {
    Icon::new(&[
        Shadow("M1 22.3A3 0.6 0 1 1 7 22.3A3 0.6 0 1 1 1 22.3Z"),
        Body("M2 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M3 3h18"),
        Line("M20 7H8"),
        Line("M20 11H8"),
        Line("M10 19h10"),
        Line("M8 15h12"),
        Line("M4 3v14"),
        Line("M2 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
