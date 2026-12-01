use crate::{Icon, Layer::*};

pub fn layers_arrow_down() -> Icon {
    Icon::new(&[
        Line("M12 7v15"),
        Line("M2 12a1 1 0 00.58.91l5.093 2.316"),
        Line("M22 12a1 1 0 01-.59.92l-5.077 2.308"),
        Line("M8 10.37 2.6 7.91a1 1 0 010-1.831l8.57-3.9a2 2 0 011.66.001l8.59 3.91a1 1 0 010 1.831l-5.392 2.45"),
        Line("m9 19 3 3 3-3"),
    ])
}
