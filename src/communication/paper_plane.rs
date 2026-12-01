use crate::{Icon, Layer::*};

pub fn paper_plane() -> Icon {
    Icon::new(&[Line("m4 12 16-8-6 16-2.5-6.5Z")]).stroke_width(1.9)
}
