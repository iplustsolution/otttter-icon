use crate::{Icon, Layer::*};

pub fn monitor_dot() -> Icon {
    Icon::new(&[
        Shadow("M16 22.3A3 0.6 0 1 1 22 22.3A3 0.6 0 1 1 16 22.3Z"),
        Body("M16 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
        Highlight("M17.596 5.721A0.9 0.495 -40 1 1 18.975 4.564A0.9 0.495 -40 1 1 17.596 5.721Z"),
        Line("M12 17v4"),
        Line("M22 12.307V15a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h8.693"),
        Line("M8 21h8"),
        Line("M16 6a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z"),
    ])
}
