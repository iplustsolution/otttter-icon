use crate::{Icon, Layer::*};

pub fn zodiac_taurus() -> Icon {
    Icon::new(&[
        Shadow("M6.96 22.3A5.04 0.6 0 1 1 17.04 22.3A5.04 0.6 0 1 1 6.96 22.3Z"),
        Body("M6 15a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
        Highlight("M8.912 13.95A1.7 0.935 -40 1 1 11.517 11.764A1.7 0.935 -40 1 1 8.912 13.95Z"),
        Line("M6 15a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
        Line("M18 3A6 6 0 0 1 6 3"),
    ])
}
