use crate::{Icon, Layer::*};

pub fn circle_small() -> Icon {
    Icon::new(&[
        Shadow("M6.96 19.3A5.04 0.6 0 1 1 17.04 19.3A5.04 0.6 0 1 1 6.96 19.3Z"),
        Body("M6 12a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
        Highlight("M8.912 10.95A1.7 0.935 -40 1 1 11.517 8.764A1.7 0.935 -40 1 1 8.912 10.95Z"),
        Line("M6 12a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
    ])
}
