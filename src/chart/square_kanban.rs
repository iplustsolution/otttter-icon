use crate::{Icon, Layer::*};

pub fn square_kanban() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight(
            "M10.238 15.193A2.3 1.265 -40 1 1 13.762 12.236A2.3 1.265 -40 1 1 10.238 15.193Z",
        ),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M8 7v7"),
        Line("M12 7v4"),
        Line("M16 7v9"),
    ])
}
