use crate::{Icon, Layer::*};

pub fn text_initial() -> Icon {
    Icon::new(&[
        Shadow("M4 20.3A3 0.6 0 1 1 10 20.3A3 0.6 0 1 1 4 20.3Z"),
        Body("M6.625 5.125L7.125 4.875L8.125 5.875L9.5 8.875L8.5 10L7.625 10L5.5 10L4.5 9L5.875 5.875Z"),
        Line("M15 5h6"),
        Line("M15 12h6"),
        Line("M3 19h18"),
        Line("m3 12 3.553-7.724a.5.5 0 0 1 .894 0L11 12"),
        Line("M3.92 10h6.16"),
    ])
}
