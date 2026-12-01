use crate::{Icon, Layer::*};

pub fn user_plus() -> Icon {
    Icon::new(&[
        Shadow("M5.64 22.3A3.36 0.6 0 1 1 12.36 22.3A3.36 0.6 0 1 1 5.64 22.3Z"),
        Body("M5 7a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Highlight("M7.147 6.37A1.02 0.561 -40 1 1 8.71 5.059A1.02 0.561 -40 1 1 7.147 6.37Z"),
        Line("M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"),
        Line("M5 7a4 4 0 1 0 8 0a4 4 0 1 0 -8 0Z"),
        Line("M19 8L19 14"),
        Line("M22 11L16 11"),
    ])
}
