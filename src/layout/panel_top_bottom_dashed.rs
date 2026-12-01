use crate::{Icon, Layer::*};

pub fn panel_top_bottom_dashed() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M6.238 7.764A2.3 1.265 -40 1 1 9.762 4.807A2.3 1.265 -40 1 1 6.238 7.764Z"),
        Line("M14 15h1"),
        Line("M14 9h1"),
        Line("M19 15h2"),
        Line("M19 9h2"),
        Line("M3 15h2"),
        Line("M3 9h2"),
        Line("M9 15h1"),
        Line("M9 9h1"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
    ])
}
