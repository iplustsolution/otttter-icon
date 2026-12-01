use crate::{Icon, Layer::*};

pub fn asterism() -> Icon {
    Icon::new(&[
        Line("M12 2v8"),
        Line("m14.5 15 7 4"),
        Line("m14.5 19 7-4"),
        Line("M18 13v8"),
        Line("m2.5 15 7 4"),
        Line("m2.5 19 7-4"),
        Line("M6 13v8"),
        Line("m8.5 4 7 4"),
        Line("m8.5 8 7-4"),
    ])
}
