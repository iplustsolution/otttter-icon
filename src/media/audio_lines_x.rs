use crate::{Icon, Layer::*};

pub fn audio_lines_x() -> Icon {
    Icon::new(&[
        Line("M10 3v18"),
        Line("M14 8v6.35"),
        Line("m17 17 5 5"),
        Line("M18 5v8.1"),
        Line("M2 10v3"),
        Line("M22 10v3"),
        Line("m22 17-5 5"),
        Line("M6 6v11"),
    ])
}
