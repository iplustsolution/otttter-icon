use crate::{Icon, Layer::*};

pub fn user_round_plus() -> Icon {
    Icon::new(&[
        Shadow("M5.8 23.1A4.2 0.6 0 1 1 14.2 23.1A4.2 0.6 0 1 1 5.8 23.1Z"),
        Body("M5 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Highlight("M7.53 7.16A1.36 0.748 -40 1 1 9.613 5.412A1.36 0.748 -40 1 1 7.53 7.16Z"),
        Line("M2 21a8 8 0 0 1 13.292-6"),
        Line("M5 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Line("M19 16v6"),
        Line("M22 19h-6"),
    ])
}
