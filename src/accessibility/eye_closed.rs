use crate::{Icon, Layer::*};

pub fn eye_closed() -> Icon {
    Icon::new(&[
        Line("m15 18-.722-3.25"),
        Line("M2 8a10.645 10.645 0 0 0 20 0"),
        Line("m20 15-1.726-2.05"),
        Line("m4 15 1.726-2.05"),
        Line("m9 18 .722-3.25"),
    ])
}
