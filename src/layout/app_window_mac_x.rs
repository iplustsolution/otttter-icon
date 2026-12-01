use crate::{Icon, Layer::*};

pub fn app_window_mac_x() -> Icon {
    Icon::new(&[
        Line("M10 8h.01"),
        Line("M12.5 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4.5"),
        Line("m16.5 14.5 5 5"),
        Line("m21.5 14.5-5 5"),
        Line("M6 8h.01"),
    ])
}
