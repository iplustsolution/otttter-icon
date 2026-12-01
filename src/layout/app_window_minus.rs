use crate::{Icon, Layer::*};

pub fn app_window_minus() -> Icon {
    Icon::new(&[
        Shadow("M4.5 21.3A7.5 0.6 0 1 1 19.5 21.3A7.5 0.6 0 1 1 4.5 21.3Z"),
        Body("M3.625 4L13 4L14 5L14 7L13 8L12.375 8L3 8L2 7L2 5.625Z"),
        Body("M14 5.25L15 4L17 4L18 5L18 6.75L17 8L15 8L14 7Z"),
        Body("M18 5.25L19 4L20.375 4L21.875 5.375L22 6.75L21 8L19 8L18 7Z"),
        Highlight("M5.525 6.507A0.9 0.495 -40 1 1 6.904 5.35A0.9 0.495 -40 1 1 5.525 6.507Z"),
        Line("M13.354 20H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v7"),
        Line("M14 4v4"),
        Line("M16 17h6"),
        Line("M18 4v4"),
        Line("M22 8H2"),
    ])
}
