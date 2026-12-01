use crate::{Icon, Layer::*};

pub fn venus() -> Icon {
    Icon::new(&[
        Shadow("M6.96 23.1A5.04 0.6 0 1 1 17.04 23.1A5.04 0.6 0 1 1 6.96 23.1Z"),
        Body("M6 9a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
        Highlight("M8.912 7.95A1.7 0.935 -40 1 1 11.517 5.764A1.7 0.935 -40 1 1 8.912 7.95Z"),
        Line("M12 15v7"),
        Line("M9 19h6"),
        Line("M6 9a6 6 0 1 0 12 0a6 6 0 1 0 -12 0Z"),
    ])
}
