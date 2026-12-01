use crate::{Icon, Layer::*};

pub fn save_plus() -> Icon {
    Icon::new(&[
        Line("M12.5 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10.2a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V12"),
        Line("M16 13H8a1 1 0 0 0-1 1v7"),
        Line("M19 22v-6"),
        Line("M22 19h-6"),
        Line("M7 3v4a1 1 0 0 0 1 1h7"),
    ])
}
