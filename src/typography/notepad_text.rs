use crate::{Icon, Layer::*};

pub fn notepad_text() -> Icon {
    Icon::new(&[
        Shadow("M5.28 23.1A6.72 0.6 0 1 1 18.72 23.1A6.72 0.6 0 1 1 5.28 23.1Z"),
        Body("M6 4h12a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M8.428 8.185A1.399 0.77 -40 1 1 10.572 6.386A1.399 0.77 -40 1 1 8.428 8.185Z"),
        Line("M8 2v4"),
        Line("M12 2v4"),
        Line("M16 2v4"),
        Line("M6 4h12a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M8 10h6"),
        Line("M8 14h8"),
        Line("M8 18h5"),
    ])
}
