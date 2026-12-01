use crate::{Icon, Layer::*};

pub fn cloud_sync() -> Icon {
    Icon::new(&[
        Line("m17 18-1.535 1.605a5 5 0 0 1-8-1.5"),
        Line("M17 22v-4h-4"),
        Line("M20.996 15.251A4.5 4.5 0 0 0 17.495 8h-1.79a7 7 0 1 0-12.709 5.607"),
        Line("M7 10v4h4"),
        Line("m7 14 1.535-1.605a5 5 0 0 1 8 1.5"),
    ])
}
