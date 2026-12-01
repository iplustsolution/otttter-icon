use crate::{Icon, Layer::*};

pub fn rectangle_ellipsis() -> Icon {
    Icon::new(&[
        Shadow("M4.5 19.3A7.5 0.6 0 1 1 19.5 19.3A7.5 0.6 0 1 1 4.5 19.3Z"),
        Body("M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Highlight("M7.483 10.593A1.7 0.935 -40 1 1 10.088 8.407A1.7 0.935 -40 1 1 7.483 10.593Z"),
        Line("M4 6h16a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-8a2 2 0 0 1 2 -2Z"),
        Line("M12 12h.01"),
        Line("M17 12h.01"),
        Line("M7 12h.01"),
    ])
}
