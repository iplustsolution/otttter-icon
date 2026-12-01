use crate::{Icon, Layer::*};

pub fn trending_up_down() -> Icon {
    Icon::new(&[
        Line("M14.828 14.828 21 21"),
        Line("M21 16v5h-5"),
        Line("m21 3-9 9-4-4-6 6"),
        Line("M21 8V3h-5"),
    ])
}
