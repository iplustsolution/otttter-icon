use crate::{Icon, Layer::*};

pub fn cross() -> Icon {
    Icon::new(&[Line("M18 6 6 18M6 6l12 12")]).stroke_width(1.9)
}
