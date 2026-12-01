use crate::{Icon, Layer::*};

pub fn x_line_top() -> Icon {
    Icon::new(&[Line("M18 4H6"), Line("M18 8 6 20"), Line("m6 8 12 12")])
}
