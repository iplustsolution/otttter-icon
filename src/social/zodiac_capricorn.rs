use crate::{Icon, Layer::*};

pub fn zodiac_capricorn() -> Icon {
    Icon::new(&[
        Shadow("M14 22.3A3 0.6 0 1 1 20 22.3A3 0.6 0 1 1 14 22.3Z"),
        Body("M14 17a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight(
            "M15.596 16.721A0.9 0.495 -40 1 1 16.975 15.564A0.9 0.495 -40 1 1 15.596 16.721Z",
        ),
        Line("M11 21a3 3 0 0 0 3-3V6.5a1 1 0 0 0-7 0"),
        Line("M7 19V6a3 3 0 0 0-3-3h0"),
        Line("M14 17a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
