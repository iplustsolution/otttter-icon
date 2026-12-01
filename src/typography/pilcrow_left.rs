use crate::{Icon, Layer::*};

pub fn pilcrow_left() -> Icon {
    Icon::new(&[
        Shadow("M8 23.1A3 0.6 0 1 1 14 23.1A3 0.6 0 1 1 8 23.1Z"),
        Body("M9.25 3.875L10.5 3L13 3L14 4L14 8L13.25 8.625L13 9L10.5 9L9.875 8.75L8.25 7.125L8 5.5L8.25 4.875Z"),
        Highlight("M9.596 5.721A0.9 0.495 -40 1 1 10.975 4.564A0.9 0.495 -40 1 1 9.596 5.721Z"),
        Line("M14 3v11"),
        Line("M14 9h-3a3 3 0 0 1 0-6h9"),
        Line("M18 3v11"),
        Line("M22 18H2l4-4"),
        Line("m6 22-4-4"),
    ])
}
