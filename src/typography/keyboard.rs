use crate::{Icon, Layer::*};

pub fn keyboard() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
        Highlight(
            "M5.483 11.153A1.794 0.987 -40 1 1 8.231 8.847A1.794 0.987 -40 1 1 5.483 11.153Z",
        ),
        Line("M10 8h.01"),
        Line("M12 12h.01"),
        Line("M14 8h.01"),
        Line("M16 12h.01"),
        Line("M18 8h.01"),
        Line("M6 8h.01"),
        Line("M7 16h10"),
        Line("M8 12h.01"),
        Line("M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z"),
    ])
}
