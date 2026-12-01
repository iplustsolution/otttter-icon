use crate::{Icon, Layer::*};

pub fn arrow_right() -> Icon {
    Icon::new(&[Line("M5 12h14M13 6l6 6-6 6")]).stroke_width(1.9)
}
