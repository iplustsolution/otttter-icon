use crate::{Icon, Layer::*};

pub fn audio_lines() -> Icon {
    Icon::new(&[
        Line("M2 10v3"),
        Line("M6 6v11"),
        Line("M10 3v18"),
        Line("M14 8v7"),
        Line("M18 5v13"),
        Line("M22 10v3"),
    ])
}
