use crate::{Icon, Layer::*};

pub fn haze() -> Icon {
    Icon::new(&[
        Line("m5.2 6.2 1.4 1.4"),
        Line("M2 13h2"),
        Line("M20 13h2"),
        Line("m17.4 7.6 1.4-1.4"),
        Line("M22 17H2"),
        Line("M22 21H2"),
        Line("M16 13a4 4 0 0 0-8 0"),
        Line("M12 5V2.5"),
    ])
}
