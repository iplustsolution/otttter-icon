use crate::{Icon, Layer::*};

pub fn audio_lines_off() -> Icon {
    Icon::new(&[
        Line("M10 10v11"),
        Line("M10 3v1.35"),
        Line("M14 14v1"),
        Line("M14 8v.35"),
        Line("M18 5v7.35"),
        Line("M2 10v3"),
        Line("m2 2 20 20"),
        Line("M22 10v3"),
        Line("M6 6v11"),
    ])
}
