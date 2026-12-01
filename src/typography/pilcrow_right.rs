use crate::{Icon, Layer::*};

pub fn pilcrow_right() -> Icon {
    Icon::new(&[
        Shadow("M4 23.1A3 0.6 0 1 1 10 23.1A3 0.6 0 1 1 4 23.1Z"),
        Body("M9.75 3.875L10 4L10 8L9 9L6.5 9L5.875 8.75L4.75 7.625L4.125 6.875L4 5.5L4.25 4.875L5.875 3.25L6.5 3L9 3Z"),
        Highlight("M5.596 5.721A0.9 0.495 -40 1 1 6.975 4.564A0.9 0.495 -40 1 1 5.596 5.721Z"),
        Line("M10 3v11"),
        Line("M10 9H7a1 1 0 0 1 0-6h8"),
        Line("M14 3v11"),
        Line("m18 14 4 4H2"),
        Line("m22 18-4 4"),
    ])
}
