use crate::{Icon, Layer::*};

pub fn presentation() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("M4 3L20 3L21 4L21 14.375L19.75 15.75L19.375 16L4.375 15.875L3 14.375L3 4Z"),
        Highlight("M7.71 8.345A1.87 1.029 -40 1 1 10.575 5.941A1.87 1.029 -40 1 1 7.71 8.345Z"),
        Line("M2 3h20"),
        Line("M21 3v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V3"),
        Line("m7 21 5-5 5 5"),
    ])
}
