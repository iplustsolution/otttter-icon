use crate::{Icon, Layer::*};

pub fn eye() -> Icon {
    Icon::new(&[
        Line("M2.5 12c2.2-4.3 5.4-6.5 9.5-6.5s7.3 2.2 9.5 6.5c-2.2 4.3-5.4 6.5-9.5 6.5S4.7 16.3 2.5 12Z"),
        Line("M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
