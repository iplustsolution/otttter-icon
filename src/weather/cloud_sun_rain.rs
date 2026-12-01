use crate::{Icon, Layer::*};

pub fn cloud_sun_rain() -> Icon {
    Icon::new(&[
        Line("M12 2v2"),
        Line("m4.93 4.93 1.41 1.41"),
        Line("M20 12h2"),
        Line("m19.07 4.93-1.41 1.41"),
        Line("M15.947 12.65a4 4 0 0 0-5.925-4.128"),
        Line("M3 20a5 5 0 1 1 8.9-4H13a3 3 0 0 1 2 5.24"),
        Line("M11 20v2"),
        Line("M7 19v2"),
    ])
}
