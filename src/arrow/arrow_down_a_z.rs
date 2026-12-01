use crate::{Icon, Layer::*};

pub fn arrow_down_a_z() -> Icon {
    Icon::new(&[
        Shadow("M14.5 21.3A3 0.6 0 1 1 20.5 21.3A3 0.6 0 1 1 14.5 21.3Z"),
        Body("M19.75 5.75L20 6.125L20 7L19 8L16 8L15 7L15 6.5L15.125 5.75L17.125 4L18.25 4.125Z"),
        Highlight("M16.382 6.507A0.9 0.495 -40 1 1 17.761 5.35A0.9 0.495 -40 1 1 16.382 6.507Z"),
        Line("m3 16 4 4 4-4"),
        Line("M7 20V4"),
        Line("M20 8h-5"),
        Line("M15 10V6.5a2.5 2.5 0 0 1 5 0V10"),
        Line("M15 14h5l-5 6h5"),
    ])
}
