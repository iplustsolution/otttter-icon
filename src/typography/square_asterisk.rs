use crate::{Icon, Layer::*};

pub fn square_asterisk() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M7.381 8.336A2.3 1.265 -40 1 1 10.905 5.379A2.3 1.265 -40 1 1 7.381 8.336Z"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M12 8v8"),
        Line("m8.5 14 7-4"),
        Line("m8.5 10 7 4"),
    ])
}
