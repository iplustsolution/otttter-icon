use crate::{Icon, Layer::*};

pub fn folder_key() -> Icon {
    Icon::new(&[
        Shadow("M16 23.1A3 0.6 0 1 1 22 23.1A3 0.6 0 1 1 16 23.1Z"),
        Body("M17 20a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M13 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v1.36"),
        Line("M19 12v6"),
        Line("M19 14h2"),
        Line("M17 20a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
    ])
}
