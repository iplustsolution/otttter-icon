use crate::{Icon, Layer::*};

pub fn upload() -> Icon {
    Icon::new(&[
        Line("M12 3v12"),
        Line("m17 8-5-5-5 5"),
        Line("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
    ])
}
