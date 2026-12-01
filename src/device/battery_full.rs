use crate::{Icon, Layer::*};

pub fn battery_full() -> Icon {
    Icon::new(&[
        Shadow("M3.28 19.3A6.72 0.6 0 1 1 16.72 19.3A6.72 0.6 0 1 1 3.28 19.3Z"),
        Body("M4 6h12a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Highlight("M7.484 9.281A1.326 0.729 -40 1 1 9.516 7.576A1.326 0.729 -40 1 1 7.484 9.281Z"),
        Line("M10 10v4"),
        Line("M14 10v4"),
        Line("M22 14v-4"),
        Line("M6 10v4"),
        Line("M4 6h12a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
    ])
}
