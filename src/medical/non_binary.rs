use crate::{Icon, Layer::*};

pub fn non_binary() -> Icon {
    Icon::new(&[
        Shadow("M7.8 23.1A4.2 0.6 0 1 1 16.2 23.1A4.2 0.6 0 1 1 7.8 23.1Z"),
        Body("M7 17a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
        Highlight("M9.53 16.16A1.36 0.748 -40 1 1 11.613 14.412A1.36 0.748 -40 1 1 9.53 16.16Z"),
        Line("M12 2v10"),
        Line("m8.5 4 7 4"),
        Line("m8.5 8 7-4"),
        Line("M7 17a5 5 0 1 0 10 0a5 5 0 1 0 -10 0Z"),
    ])
}
