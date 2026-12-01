use crate::{Icon, Layer::*};

pub fn square_padding() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M8.524 11.764A2.3 1.265 -40 1 1 12.048 8.807A2.3 1.265 -40 1 1 8.524 11.764Z"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M14 17h-4"),
        Line("M14 7h-4"),
        Line("M17 14v-4"),
        Line("M7 14v-4"),
    ])
}
