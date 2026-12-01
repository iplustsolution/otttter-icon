use crate::{Icon, Layer::*};

pub fn circle_list() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M3.81 12.193A2.3 1.265 -40 1 1 7.333 9.236A2.3 1.265 -40 1 1 3.81 12.193Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M12 12h4"),
        Line("M12 16h4"),
        Line("M12 8h4"),
        Line("M8 12h.01"),
        Line("M8 16h.01"),
        Line("M8 8h.01"),
    ])
}
