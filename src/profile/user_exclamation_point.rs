use crate::{Icon, Layer::*};

pub fn user_exclamation_point() -> Icon {
    Icon::new(&[
        Shadow("M8.64 22.3A3.36 0.6 0 1 1 15.36 22.3A3.36 0.6 0 1 1 8.64 22.3Z"),
        Body("M8 7a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Highlight("M10.147 6.37A1.02 0.561 -40 1 1 11.71 5.059A1.02 0.561 -40 1 1 10.147 6.37Z"),
        Line("M15 15H9a4 4 0 00-4 4v2"),
        Line("M18.988 13v4"),
        Line("M18.988 21h.01"),
        Line("M8 7a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
    ])
}
