use crate::{Icon, Layer::*};

pub fn sunset() -> Icon {
    Icon::new(&[
        Line("M12 9V3"),
        Line("m15 6-3 3-3-3"),
        Line("M16 17a4 4 0 00-8 0"),
        Line("m19.07 9.93-1.41 1.41"),
        Line("M2 17h2"),
        Line("M20 17h2"),
        Line("M22 21H2"),
        Line("m4.93 9.93 1.41 1.41"),
    ])
}
