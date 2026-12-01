use crate::{Icon, Layer::*};

pub fn anchor() -> Icon {
    Icon::new(&[
        Shadow("M9 23.1A3 0.6 0 1 1 15 23.1A3 0.6 0 1 1 9 23.1Z"),
        Body("M10 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M12 6v16"),
        Line("m19 13 2-1a9 9 0 0 1-18 0l2 1"),
        Line("M9 11h6"),
        Line("M10 4a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
