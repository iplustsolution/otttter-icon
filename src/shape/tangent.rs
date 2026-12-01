use crate::{Icon, Layer::*};

pub fn tangent() -> Icon {
    Icon::new(&[
        Shadow("M3.36 23.1A7.14 0.6 0 1 1 17.64 23.1A7.14 0.6 0 1 1 3.36 23.1Z"),
        Body("M15 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Body("M2 17a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M15 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M15.59 5.41 5.41 15.59"),
        Line("M2 17a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M12 22s-4-9-1.5-11.5S22 12 22 12"),
    ])
}
