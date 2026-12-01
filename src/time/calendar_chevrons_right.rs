use crate::{Icon, Layer::*};

pub fn calendar_chevrons_right() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M4.625 3L7 3L7.875 4L8.125 4L9 3L15 3L15.875 4L16.125 4L17 3L19.375 3L21 4.625L21 8L20.625 8.25L20 9L4 9L3 8L3 4.625Z"),
        Highlight("M9.025 6.007A0.9 0.495 -40 1 1 10.404 4.85A0.9 0.495 -40 1 1 9.025 6.007Z"),
        Line("m13 21 3-3-3-3"),
        Line("M16 2v3"),
        Line("m19 21 3-3-3-3"),
        Line("M21 11.5V5a2 2 0 00-2-2H5a2 2 0 00-2 2v14a2 2 0 002 2h4"),
        Line("M3 9h18"),
        Line("M8 2v3"),
    ])
}
