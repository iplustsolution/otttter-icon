use crate::{Icon, Layer::*};

pub fn cloud_download() -> Icon {
    Icon::new(&[
        Line("M12 21v-8"),
        Line("M5 16.748A7 7 0 1115.71 9h1.79a4.5 4.5 0 011.5 8.742"),
        Line("m9 18 3 3 3-3"),
    ])
}
