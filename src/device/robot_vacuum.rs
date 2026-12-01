use crate::{Icon, Layer::*};

pub fn robot_vacuum() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M7.024 15.407A2.3 1.265 -40 1 1 10.548 12.45A2.3 1.265 -40 1 1 7.024 15.407Z"),
        Line("M11 17h2"),
        Line("M12 12h.01"),
        Line("M17 12a5 5 0 00-10 0"),
        Line("M19 2v2.8"),
        Line("M2 5h2.8"),
        Line("M22 5h-2.8"),
        Line("M5 2v2.8"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
    ])
}
