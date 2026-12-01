use crate::{Icon, Layer::*};

pub fn app_window_mac_plus() -> Icon {
    Icon::new(&[
        Line("M10 8h.01"),
        Line("M16 17h6"),
        Line("M19 14v6"),
        Line("M22 11V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h9"),
        Line("M6 8h.01"),
    ])
}
