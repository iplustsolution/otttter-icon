use crate::{Icon, Layer::*};

pub fn chevrons_up_down() -> Icon {
    Icon::new(&[Line("m7 15 5 5 5-5"), Line("m7 9 5-5 5 5")])
}
