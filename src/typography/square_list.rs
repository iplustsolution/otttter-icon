use crate::{Icon, Layer::*};

pub fn square_list() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Highlight("M8.911 6.867A1.794 0.987 -40 1 1 11.66 4.561A1.794 0.987 -40 1 1 8.911 6.867Z"),
        Line("M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z"),
        Line("M12 12h4"),
        Line("M12 16h4"),
        Line("M12 8h4"),
        Line("M8 12h.01"),
        Line("M8 16h.01"),
        Line("M8 8h.01"),
    ])
}
