use crate::{Icon, Layer::*};

pub fn square_split_horizontal() -> Icon {
    Icon::new(&[
        Line("M12 2v20"),
        Line("M16 3h3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-3"),
        Line("M8 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3"),
    ])
}
