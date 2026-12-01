use crate::{Icon, Layer::*};

pub fn panel_left_right_dashed() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M4.524 9.478A2.3 1.265 -40 1 1 8.048 6.522A2.3 1.265 -40 1 1 4.524 9.478Z"),
        Line("M15 10V9"),
        Line("M15 15v-1"),
        Line("M15 21v-2"),
        Line("M15 5V3"),
        Line("M9 10V9"),
        Line("M9 15v-1"),
        Line("M9 21v-2"),
        Line("M9 5V3"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
    ])
}
