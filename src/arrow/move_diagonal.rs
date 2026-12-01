use crate::{Icon, Layer::*};

pub fn move_diagonal() -> Icon {
    Icon::new(&[Line("M11 19H5v-6"), Line("M13 5h6v6"), Line("M19 5 5 19")])
}
