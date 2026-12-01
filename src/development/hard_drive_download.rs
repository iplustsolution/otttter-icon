use crate::{Icon, Layer::*};

pub fn hard_drive_download() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M4 14h16a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
        Highlight("M8.004 17.156A1.02 0.561 -40 1 1 9.567 15.844A1.02 0.561 -40 1 1 8.004 17.156Z"),
        Line("M10 18h.01"),
        Line("M12 2v8"),
        Line("m15 7-3 3-3-3"),
        Line("M6 18h.01"),
        Line("M4 14h16a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-4a2 2 0 0 1 2 -2Z"),
    ])
}
