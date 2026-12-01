use crate::{Icon, Layer::*};

pub fn list_start() -> Icon {
    Icon::new(&[
        Line("M3 5h6"),
        Line("M3 12h13"),
        Line("M3 19h13"),
        Line("m16 8-3-3 3-3"),
        Line("M21 19V7a2 2 0 0 0-2-2h-6"),
    ])
}
