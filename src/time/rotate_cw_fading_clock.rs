use crate::{Icon, Layer::*};

pub fn rotate_cw_fading_clock() -> Icon {
    Icon::new(&[
        Line("M12 3a9.75 9.75 0 0 1 6.74 2.74"),
        Line("M18.74 5.74 21 8"),
        Line("M21 8V3"),
        Line("M7.5 19.794c-6-3.464-6-12.124 0-15.588"),
        Line("M7.5 4.206A9 9 0 0 1 12 3"),
        Line("M12 7v5l4 2"),
        Line("M14 20.775A9 9 0 0 1 12 21"),
        Line("M19 17.656a9 9 0 0 1-1.5 1.456"),
        Line("M21 12a9 9 0 0 1-.228 2"),
        Line("M21 8h-5"),
    ])
}
