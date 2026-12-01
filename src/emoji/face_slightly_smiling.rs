use crate::{Icon, Layer::*};

pub fn face_slightly_smiling() -> Icon {
    Icon::new(&[
        Shadow("M4.5 23.1A7.5 0.6 0 1 1 19.5 23.1A7.5 0.6 0 1 1 4.5 23.1Z"),
        Body("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
        Highlight("M5.738 8.336A2.3 1.265 -40 1 1 9.262 5.379A2.3 1.265 -40 1 1 5.738 8.336Z"),
        Line("M15 10V9"),
        Line("M16.472 15a6 6 0 01-8.943 0"),
        Line("M9 10V9"),
        Line("M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0Z"),
    ])
}
