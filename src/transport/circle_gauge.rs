use crate::{Icon, Layer::*};

pub fn circle_gauge() -> Icon {
    Icon::new(&[
        Shadow("M9 23.1A3 0.6 0 1 1 15 23.1A3 0.6 0 1 1 9 23.1Z"),
        Body("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M15.6 2.7a10 10 0 1 0 5.7 5.7"),
        Line("M10 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M13.4 10.6 19 5"),
    ])
}
