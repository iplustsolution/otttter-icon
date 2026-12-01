use crate::{Icon, Layer::*};

pub fn scaling() -> Icon {
    Icon::new(&[
        Line("M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"),
        Line("M14 15H9v-5"),
        Line("M16 3h5v5"),
        Line("M21 3 9 15"),
    ])
}
