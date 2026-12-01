use crate::{Icon, Layer::*};

pub fn tick() -> Icon {
    Icon::new(&[Line("m5 12.5 4.5 4.5L19 7.5")]).stroke_width(1.9)
}
