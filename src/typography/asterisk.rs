use crate::{Icon, Layer::*};

pub fn asterisk() -> Icon {
    Icon::new(&[
        Line("M12 5v14"),
        Line("m18.065 8.496-12.125 7"),
        Line("m5.94 8.504 12.125 7"),
    ])
}
