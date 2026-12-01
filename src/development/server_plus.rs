use crate::{Icon, Layer::*};

pub fn server_plus() -> Icon {
    Icon::new(&[
        Line("M12.5 10H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v2"),
        Line("M16 12h6"),
        Line("M19 9v6"),
        Line("M22 18v2a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h8.5"),
        Line("M6 18h.01"),
        Line("M6 6h.01"),
    ])
}
