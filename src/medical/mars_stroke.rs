use crate::{Icon, Layer::*};

pub fn mars_stroke() -> Icon {
    Icon::new(&[
        Shadow("M3.96 22.3A5.04 0.6 0 1 1 14.04 22.3A5.04 0.6 0 1 1 3.96 22.3Z"),
        Body("M3 15a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
        Highlight("M5.912 13.95A1.7 0.935 -40 1 1 8.517 11.764A1.7 0.935 -40 1 1 5.912 13.95Z"),
        Line("m14 6 4 4"),
        Line("M17 3h4v4"),
        Line("m21 3-7.75 7.75"),
        Line("M3 15a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
    ])
}
