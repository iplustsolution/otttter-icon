use crate::{Icon, Layer::*};

pub fn option() -> Icon {
    Icon::new(&[
        Line("M14 3h7"),
        Line("M3 3h5.28a1 1 0 0 1 .948.684l5.544 16.632a1 1 0 0 0 .949.684H21"),
    ])
}
