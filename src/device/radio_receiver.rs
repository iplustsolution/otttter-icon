use crate::{Icon, Layer::*};

pub fn radio_receiver() -> Icon {
    Icon::new(&[
        Shadow("M4.5 19.3A7.5 0.6 0 1 1 19.5 19.3A7.5 0.6 0 1 1 4.5 19.3Z"),
        Body("M4 8h16a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
        Highlight("M8.004 11.37A1.02 0.561 -40 1 1 9.567 10.059A1.02 0.561 -40 1 1 8.004 11.37Z"),
        Line("M5 16v2"),
        Line("M19 16v2"),
        Line("M4 8h16a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
        Line("M18 12h.01"),
    ])
}
