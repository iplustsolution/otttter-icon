use crate::{Icon, Layer::*};

pub fn text_cursor_input() -> Icon {
    Icon::new(&[
        Line("M12 20h-1a2 2 0 0 1-2-2 2 2 0 0 1-2 2H6"),
        Line("M13 8h7a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-7"),
        Line("M5 16H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h1"),
        Line("M6 4h1a2 2 0 0 1 2 2 2 2 0 0 1 2-2h1"),
        Line("M9 6v12"),
    ])
}
