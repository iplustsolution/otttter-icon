use crate::{Icon, Layer::*};

pub fn notebook_dot() -> Icon {
    Icon::new(&[
        Shadow("M15 23.1A3 0.6 0 1 1 21 23.1A3 0.6 0 1 1 15 23.1Z"),
        Body("M15 5a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M16.596 4.721A0.9 0.495 -40 1 1 17.975 3.564A0.9 0.495 -40 1 1 16.596 4.721Z"),
        Line("M16 11.75V22"),
        Line("M2 10h4"),
        Line("M2 14h4"),
        Line("M2 18h4"),
        Line("M2 6h4"),
        Line("M20 11.75V20a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h5.65"),
        Line("M15 5a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
