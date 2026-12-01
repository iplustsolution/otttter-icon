use crate::{Icon, Layer::*};

pub fn library() -> Icon {
    Icon::new(&[
        Line("m16 6 4 14"),
        Line("M12 6v14"),
        Line("M8 8v12"),
        Line("M4 4v16"),
    ])
}
