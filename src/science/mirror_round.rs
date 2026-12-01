use crate::{Icon, Layer::*};

pub fn mirror_round() -> Icon {
    Icon::new(&[
        Shadow("M5.28 23.1A6.72 0.6 0 1 1 18.72 23.1A6.72 0.6 0 1 1 5.28 23.1Z"),
        Body("M4 10a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
        Highlight(
            "M7.126 11.653A1.794 0.987 -40 1 1 9.874 9.347A1.794 0.987 -40 1 1 7.126 11.653Z",
        ),
        Line("M10 6.6 8.6 8"),
        Line("M12 18v4"),
        Line("M15 7.5 9.5 13"),
        Line("M7 22h10"),
        Line("M4 10a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"),
    ])
}
