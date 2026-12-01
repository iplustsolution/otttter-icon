use crate::{Icon, Layer::*};

pub fn user_round_key() -> Icon {
    Icon::new(&[
        Shadow("M6.28 22.3A6.72 0.6 0 1 1 19.72 22.3A6.72 0.6 0 1 1 6.28 22.3Z"),
        Body("M5 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Body("M17 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Highlight("M7.53 7.16A1.36 0.748 -40 1 1 9.613 5.412A1.36 0.748 -40 1 1 7.53 7.16Z"),
        Line("M19 11v6"),
        Line("M19 13h2"),
        Line("M2 21a8 8 0 0 1 12.868-6.349"),
        Line("M5 8a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Line("M17 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
