use crate::{Icon, Layer::*};

pub fn triangle_exclamation_point() -> Icon {
    Icon::new(&[
        Shadow("M4.5 22.3A7.5 0.6 0 1 1 19.5 22.3A7.5 0.6 0 1 1 4.5 22.3Z"),
        Body("m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"),
        Highlight("M6.381 14.621A2.3 1.265 -40 1 1 9.905 11.664A2.3 1.265 -40 1 1 6.381 14.621Z"),
        Line("m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"),
        Line("M12 9v4"),
        Line("M12 17h.01"),
    ])
}
