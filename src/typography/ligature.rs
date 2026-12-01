use crate::{Icon, Layer::*};

pub fn ligature() -> Icon {
    Icon::new(&[
        Line("M14 12h2v8"),
        Line("M14 20h4"),
        Line("M6 12h4"),
        Line("M6 20h4"),
        Line("M8 20V8a4 4 0 0 1 7.464-2"),
    ])
}
