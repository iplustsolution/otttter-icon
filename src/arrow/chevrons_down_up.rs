use crate::{Icon, Layer::*};

pub fn chevrons_down_up() -> Icon {
    Icon::new(&[Line("m7 20 5-5 5 5"), Line("m7 4 5 5 5-5")])
}
