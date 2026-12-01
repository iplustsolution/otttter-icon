use crate::{Icon, Layer::*};

pub fn move_down() -> Icon {
    Icon::new(&[Line("M8 18L12 22L16 18"), Line("M12 2V22")])
}
