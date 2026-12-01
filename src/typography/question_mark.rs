use crate::{Icon, Layer::*};

pub fn question_mark() -> Icon {
    Icon::new(&[
        Line("M12 15c0-2.48 5-2.99 5-6.5a5 4.5 0 00-10 0"),
        Line("M12 20h.01"),
    ])
}
