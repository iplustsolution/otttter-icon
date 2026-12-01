use crate::{Icon, Layer::*};

pub fn folder_archive() -> Icon {
    Icon::new(&[
        Shadow("M12 22.3A3 0.6 0 1 1 18 22.3A3 0.6 0 1 1 12 22.3Z"),
        Body("M13 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M13 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0Z"),
        Line("M20.9 19.8A2 2 0 0 0 22 18V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2h5.1"),
        Line("M15 11v-1"),
        Line("M15 17v-2"),
    ])
}
