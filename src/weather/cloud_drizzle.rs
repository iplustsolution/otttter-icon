use crate::{Icon, Layer::*};

pub fn cloud_drizzle() -> Icon {
    Icon::new(&[
        Line("M4 14.899A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.5 8.242"),
        Line("M8 19v1"),
        Line("M8 14v1"),
        Line("M16 19v1"),
        Line("M16 14v1"),
        Line("M12 21v1"),
        Line("M12 16v1"),
    ])
}
