use crate::{Icon, Layer::*};

pub fn antenna() -> Icon {
    Icon::new(&[
        Line("M2 12 7 2"),
        Line("m7 12 5-10"),
        Line("m12 12 5-10"),
        Line("m17 12 5-10"),
        Line("M4.5 7h15"),
        Line("M12 16v6"),
    ])
}
