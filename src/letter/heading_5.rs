use crate::{Icon, Layer::*};

pub fn heading_5() -> Icon {
    Icon::new(&[
        Line("M4 12h8"),
        Line("M4 18V6"),
        Line("M12 18V6"),
        Line("M17 13v-3h4"),
        Line("M17 17.7c.4.2.8.3 1.3.3 1.5 0 2.7-1.1 2.7-2.5S19.8 13 18.3 13H17"),
    ])
}
