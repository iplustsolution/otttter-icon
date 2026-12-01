use crate::{Icon, Layer::*};

pub fn chevrons_down() -> Icon {
    Icon::new(&[Line("m7 6 5 5 5-5"), Line("m7 13 5 5 5-5")])
}
