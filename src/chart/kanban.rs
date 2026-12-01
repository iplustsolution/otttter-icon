use crate::{Icon, Layer::*};

pub fn kanban() -> Icon {
    Icon::new(&[Line("M5 3v14"), Line("M12 3v8"), Line("M19 3v18")])
}
