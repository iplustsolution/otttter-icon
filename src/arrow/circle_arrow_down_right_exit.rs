use crate::{Icon, Layer::*};

pub fn circle_arrow_down_right_exit() -> Icon {
    Icon::new(&[
        Line("M12 22a10 10 0 1 1 10-10"),
        Line("M22 22 12 12"),
        Line("M22 16v6h-6"),
    ])
}
