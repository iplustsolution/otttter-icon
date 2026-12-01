use crate::{Icon, Layer::*};

pub fn circle_fading_plus() -> Icon {
    Icon::new(&[
        Line("M12 2a10 10 0 0 1 7.38 16.75"),
        Line("M12 8v8"),
        Line("M16 12H8"),
        Line("M2.5 8.875a10 10 0 0 0-.5 3"),
        Line("M2.83 16a10 10 0 0 0 2.43 3.4"),
        Line("M4.636 5.235a10 10 0 0 1 .891-.857"),
        Line("M8.644 21.42a10 10 0 0 0 7.631-.38"),
    ])
}
