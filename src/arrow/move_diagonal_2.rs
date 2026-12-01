use crate::{Icon, Layer::*};

pub fn move_diagonal_2() -> Icon {
    Icon::new(&[Line("M19 13v6h-6"), Line("M5 11V5h6"), Line("m5 5 14 14")])
}
