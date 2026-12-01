use crate::{Icon, Layer::*};

pub fn book_dashed() -> Icon {
    Icon::new(&[
        Line("M12 17h1.5"),
        Line("M12 22h1.5"),
        Line("M12 2h1.5"),
        Line("M17.5 22H19a1 1 0 0 0 1-1"),
        Line("M17.5 2H19a1 1 0 0 1 1 1v1.5"),
        Line("M20 14v3h-2.5"),
        Line("M20 8.5V10"),
        Line("M4 10V8.5"),
        Line("M4 19.5V14"),
        Line("M4 4.5A2.5 2.5 0 0 1 6.5 2H8"),
        Line("M8 22H6.5a1 1 0 0 1 0-5H8"),
    ])
}
