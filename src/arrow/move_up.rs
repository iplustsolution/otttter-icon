use crate::{Icon, Layer::*};

pub fn move_up() -> Icon {
    Icon::new(&[Line("M8 6L12 2L16 6"), Line("M12 2V22")])
}
