use crate::{Icon, Layer::*};

pub fn log_in() -> Icon {
    Icon::new(&[
        Line("m10 17 5-5-5-5"),
        Line("M15 12H3"),
        Line("M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"),
    ])
}
