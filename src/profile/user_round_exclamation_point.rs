use crate::{Icon, Layer::*};

pub fn user_round_exclamation_point() -> Icon {
    Icon::new(&[
        Shadow("M7.8 22.3A4.2 0.6 0 1 1 16.2 22.3A4.2 0.6 0 1 1 7.8 22.3Z"),
        Body("M7 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Highlight("M9.53 7.16A1.36 0.748 -40 1 1 11.613 5.412A1.36 0.748 -40 1 1 9.53 7.16Z"),
        Line("M19.99 13v4"),
        Line("M19.99 21H20"),
        Line("M4 21a8 8 0 0111.99-6.934"),
        Line("M7 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
    ])
}
