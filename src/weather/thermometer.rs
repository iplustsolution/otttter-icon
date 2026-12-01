use crate::{Icon, Layer::*};

pub fn thermometer() -> Icon {
    Icon::new(&[
        Shadow("M8.64 23.1A3.36 0.6 0 1 1 15.36 23.1A3.36 0.6 0 1 1 8.64 23.1Z"),
        Body("M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0Z"),
        Highlight("M11.31 8.542A0.621 0.341 -40 1 1 12.261 7.744A0.621 0.341 -40 1 1 11.31 8.542Z"),
        Line("M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0Z"),
    ])
}
