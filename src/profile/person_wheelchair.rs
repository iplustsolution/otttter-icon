use crate::{Icon, Layer::*};

pub fn person_wheelchair() -> Icon {
    Icon::new(&[
        Line("M5 13a5 5 0 008 6"),
        Line("M9 11h4"),
        Line("M9 8v6a1 1 0 001 1h5.256a1 1 0 01.958.713l1.072 3.574a1 1 0 00.958.713H19"),
        Line("M8 4a1 1 0 1 0 2 0a1 1 0 1 0 -2 0Z"),
    ])
}
