use crate::{Icon, Layer::*};

pub fn user_round_arrow_left() -> Icon {
    Icon::new(&[
        Shadow("M5.8 23.1A4.2 0.6 0 1 1 14.2 23.1A4.2 0.6 0 1 1 5.8 23.1Z"),
        Body("M5 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Highlight("M7.53 7.16A1.36 0.748 -40 1 1 9.613 5.412A1.36 0.748 -40 1 1 7.53 7.16Z"),
        Line("m19 16-3 3"),
        Line("M2 21a8 8 0 0 1 12.664-6.5"),
        Line("M22 19h-6l3 3"),
        Line("M5 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
    ])
}
