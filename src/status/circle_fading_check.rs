use crate::{Icon, Layer::*};

pub fn circle_fading_check() -> Icon {
    Icon::new(&[
        Line("M12 2a10 10 0 017.38 16.75"),
        Line("m16 9-5.5 5.5L8 12"),
        Line("M2.5 8.875a10 10 0 00-.5 3"),
        Line("M2.83 16a10 10 0 002.43 3.4"),
        Line("M4.636 5.235a10 10 0 01.891-.857"),
        Line("M8.644 21.42a10 10 0 007.631-.38"),
    ])
}
