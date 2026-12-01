use crate::{Icon, Layer::*};

pub fn ruler_dimension_line() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M4 12h16a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
        Highlight("M6.719 16.656A1.02 0.561 -40 1 1 8.281 15.344A1.02 0.561 -40 1 1 6.719 16.656Z"),
        Line("M10 15v-3"),
        Line("M14 15v-3"),
        Line("M18 15v-3"),
        Line("M2 8V4"),
        Line("M22 6H2"),
        Line("M22 8V4"),
        Line("M6 15v-3"),
        Line("M4 12h16a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
    ])
}
