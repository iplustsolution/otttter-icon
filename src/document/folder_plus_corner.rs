use crate::{Icon, Layer::*};

pub fn folder_plus_corner() -> Icon {
    Icon::new(&[
        Line("M16 17h6"),
        Line("M19 14v6"),
        Line("M22 11.354V8a2 2 0 00-2-2h-7.9a2 2 0 01-1.69-.9L9.6 3.9A2 2 0 007.93 3H4a2 2 0 00-2 2v13a2 2 0 002 2h9.354"),
    ])
}
