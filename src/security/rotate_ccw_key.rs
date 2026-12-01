use crate::{Icon, Layer::*};

pub fn rotate_ccw_key() -> Icon {
    Icon::new(&[
        Shadow("M9 22.3A3 0.6 0 1 1 15 22.3A3 0.6 0 1 1 9 22.3Z"),
        Body("M10 15a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M12 7v6"),
        Line("M12 9h2"),
        Line("M3 12a9 9 0 1 0 9-9 9.74 9.74 0 0 0-6.74 2.74L3 8"),
        Line("M3 3v5h5"),
        Line("M10 15a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
