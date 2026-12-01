use crate::{Icon, Layer::*};

pub fn clock_arrow_up() -> Icon {
    Icon::new(&[
        Line("M12 6v6l2.229 1.114"),
        Line("M18 15v6"),
        Line("m21 18-3-3-3 3"),
        Line("M21.92 13.265a10 10 0 10-8.073 8.565"),
    ])
}
