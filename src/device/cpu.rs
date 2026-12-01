use crate::{Icon, Layer::*};

pub fn cpu() -> Icon {
    Icon::new(&[
        Shadow("M5.28 23.1A6.72 0.6 0 1 1 18.72 23.1A6.72 0.6 0 1 1 5.28 23.1Z"),
        Body("M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
        Body("M9 8h6a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-6a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1Z"),
        Highlight("M5.928 7.399A1.399 0.77 -40 1 1 8.072 5.601A1.399 0.77 -40 1 1 5.928 7.399Z"),
        Line("M12 20v2"),
        Line("M12 2v2"),
        Line("M17 20v2"),
        Line("M17 2v2"),
        Line("M2 12h2"),
        Line("M2 17h2"),
        Line("M2 7h2"),
        Line("M20 12h2"),
        Line("M20 17h2"),
        Line("M20 7h2"),
        Line("M7 20v2"),
        Line("M7 2v2"),
        Line("M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
        Line("M9 8h6a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-6a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1Z"),
    ])
}
