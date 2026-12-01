use crate::{Icon, Layer::*};

pub fn smartphone_user_round() -> Icon {
    Icon::new(&[
        Shadow("M14 23.1A3 0.6 0 1 1 20 23.1A3 0.6 0 1 1 14 23.1Z"),
        Body("M14 15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M15.596 14.721A0.9 0.495 -40 1 1 16.975 13.564A0.9 0.495 -40 1 1 15.596 14.721Z",
        ),
        Line("M10 18h.01"),
        Line("M21 22a4 4 0 00-8 0"),
        Line("M9 22H6a2 2 0 01-2-2V4a2 2 0 012-2h8a2 2 0 012 2v4"),
        Line("M14 15a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
