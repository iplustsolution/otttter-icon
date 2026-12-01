use crate::{Icon, Layer::*};

pub fn frame() -> Icon {
    Icon::new(&[
        Shadow("M6.96 23.1A5.04 0.6 0 1 1 17.04 23.1A5.04 0.6 0 1 1 6.96 23.1Z"),
        Body("M7 6L17 6L18 7L18 17L17 18L7 18L6 17L6 7Z"),
        Highlight("M8.912 10.95A1.7 0.935 -40 1 1 11.517 8.764A1.7 0.935 -40 1 1 8.912 10.95Z"),
        Line("M22 6L2 6"),
        Line("M22 18L2 18"),
        Line("M6 2L6 22"),
        Line("M18 2L18 22"),
    ])
}
