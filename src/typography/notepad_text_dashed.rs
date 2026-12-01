use crate::{Icon, Layer::*};

pub fn notepad_text_dashed() -> Icon {
    Icon::new(&[
        Line("M8 2v4"),
        Line("M12 2v4"),
        Line("M16 2v4"),
        Line("M16 4h2a2 2 0 0 1 2 2v2"),
        Line("M20 12v2"),
        Line("M20 18v2a2 2 0 0 1-2 2h-1"),
        Line("M13 22h-2"),
        Line("M7 22H6a2 2 0 0 1-2-2v-2"),
        Line("M4 14v-2"),
        Line("M4 8V6a2 2 0 0 1 2-2h2"),
        Line("M8 10h6"),
        Line("M8 14h8"),
        Line("M8 18h5"),
    ])
}
