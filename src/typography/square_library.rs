use crate::{Icon, Layer::*};

pub fn square_library() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M8.307 6.416A1.091 0.6 -40 1 1 9.979 5.013A1.091 0.6 -40 1 1 8.307 6.416Z"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M7 7v10"),
        Line("M11 7v10"),
        Line("m15 7 2 10"),
    ])
}
