use crate::{Icon, Layer::*};

pub fn turkish_lira() -> Icon {
    Icon::new(&[
        Line("m14 10-8 4"),
        Line("M14 5 6 9"),
        Line("M18 12a8 8 0 01-7.003 7.937c-.547.07-.997-.385-.997-.937V4"),
    ])
}
