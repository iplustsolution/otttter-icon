use crate::{Icon, Layer::*};

pub fn layer_arrow_down() -> Icon {
    Icon::new(&[
        Line("M12 10v10"),
        Line("M22 10a1 1 0 01-.59.92l-5.077 2.308"),
        Line("M22.017 10.005a1 1 0 00-.597-.916l-8.59-3.91a2 2 0 00-1.66.001L2.6 9.08a1 1 0 00-.02 1.831l5.093 2.316"),
        Line("m9 17 3 3 3-3"),
    ])
}
