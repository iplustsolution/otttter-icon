use crate::{Icon, Layer::*};

pub fn loader() -> Icon {
    Icon::new(&[
        Line("M12 2v4"),
        Line("m16.2 7.8 2.9-2.9"),
        Line("M18 12h4"),
        Line("m16.2 16.2 2.9 2.9"),
        Line("M12 18v4"),
        Line("m4.9 19.1 2.9-2.9"),
        Line("M2 12h4"),
        Line("m4.9 4.9 2.9 2.9"),
    ])
}
