use crate::{Icon, Layer::*};

pub fn download() -> Icon {
    Icon::new(&[Line("M12 4v11M7 10l5 5 5-5M5 20h14")]).stroke_width(1.9)
}
