use crate::{Icon, Layer::*};

pub fn app_window_mac_minus() -> Icon {
    Icon::new(&[
        Line("M10 8h.01"),
        Line("M13.354 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v7"),
        Line("M16 17h6"),
        Line("M6 8h.01"),
    ])
}
