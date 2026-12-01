use crate::{Icon, Layer::*};

pub fn crosshair() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M7.068 9.675A2.3 1.265 -40 1 1 10.592 6.718A2.3 1.265 -40 1 1 7.068 9.675Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M22 12L18 12"),
        Line("M6 12L2 12"),
        Line("M12 6L12 2"),
        Line("M12 22L12 18"),
    ])
}
