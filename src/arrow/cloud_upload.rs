use crate::{Icon, Layer::*};

pub fn cloud_upload() -> Icon {
    Icon::new(&[
        Line("M12 13v8"),
        Line("M5 16.75A7 7 0 1115.71 9h1.79a4.5 4.5 0 011.5 8.742"),
        Line("m9 16 3-3 3 3"),
    ])
}
