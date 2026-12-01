use crate::{Icon, Layer::*};

pub fn import() -> Icon {
    Icon::new(&[
        Line("M12 3v12"),
        Line("m8 11 4 4 4-4"),
        Line("M8 5H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-4"),
    ])
}
