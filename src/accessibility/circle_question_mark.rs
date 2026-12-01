use crate::{Icon, Layer::*};

pub fn circle_question_mark() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M5.095 8.336A2.3 1.265 -40 1 1 8.619 5.379A2.3 1.265 -40 1 1 5.095 8.336Z"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Line("M9 9.5a3 2.5 0 016 0c0 2-2 2-3 3.5"),
        Line("M12 17h.01"),
    ])
}
