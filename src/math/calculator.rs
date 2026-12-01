use crate::{Icon, Layer::*};

pub fn calculator() -> Icon {
    Icon::new(&[
        Shadow("M5.28 23.1A6.72 0.6 0 1 1 18.72 23.1A6.72 0.6 0 1 1 5.28 23.1Z"),
        Body("M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Highlight(
            "M8.428 12.257A1.399 0.77 -40 1 1 10.572 10.458A1.399 0.77 -40 1 1 8.428 12.257Z",
        ),
        Line("M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z"),
        Line("M8 6L16 6"),
        Line("M16 14L16 18"),
        Line("M16 10h.01"),
        Line("M12 10h.01"),
        Line("M8 10h.01"),
        Line("M12 14h.01"),
        Line("M8 14h.01"),
        Line("M12 18h.01"),
        Line("M8 18h.01"),
    ])
}
