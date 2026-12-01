use crate::{Icon, Layer::*};

pub fn panel_left_dashed() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M4.524 9.478A2.3 1.265 -40 1 1 8.048 6.522A2.3 1.265 -40 1 1 4.524 9.478Z"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M9 14v1"),
        Line("M9 19v2"),
        Line("M9 3v2"),
        Line("M9 9v1"),
    ])
}
