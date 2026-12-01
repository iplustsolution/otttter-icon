use crate::{Icon, Layer::*};

pub fn ellipse() -> Icon {
    Icon::new(&[
        Shadow("M4.5 19.3A7.5 0.6 0 1 1 19.5 19.3A7.5 0.6 0 1 1 4.5 19.3Z"),
        Body("M2 12a10 6 0 1 0 20 0a10 6 0 1 0 -20 0Z"),
        Highlight("M7.483 10.95A1.7 0.935 -40 1 1 10.088 8.764A1.7 0.935 -40 1 1 7.483 10.95Z"),
        Line("M2 12a10 6 0 1 0 20 0a10 6 0 1 0 -20 0Z"),
    ])
}
