use crate::{Icon, Layer::*};

pub fn squares_intersect() -> Icon {
    Icon::new(&[
        Shadow("M8.64 23.1A3.36 0.6 0 1 1 15.36 23.1A3.36 0.6 0 1 1 8.64 23.1Z"),
        Body("M8 10a2 2 0 0 1 2-2h5a1 1 0 0 1 1 1v5a2 2 0 0 1-2 2H9a1 1 0 0 1-1-1z"),
        Highlight("M10.147 11.37A1.02 0.561 -40 1 1 11.71 10.059A1.02 0.561 -40 1 1 10.147 11.37Z"),
        Line("M10 22a2 2 0 0 1-2-2"),
        Line("M14 2a2 2 0 0 1 2 2"),
        Line("M16 22h-2"),
        Line("M2 10V8"),
        Line("M2 4a2 2 0 0 1 2-2"),
        Line("M20 8a2 2 0 0 1 2 2"),
        Line("M22 14v2"),
        Line("M22 20a2 2 0 0 1-2 2"),
        Line("M4 16a2 2 0 0 1-2-2"),
        Line("M8 10a2 2 0 0 1 2-2h5a1 1 0 0 1 1 1v5a2 2 0 0 1-2 2H9a1 1 0 0 1-1-1z"),
        Line("M8 2h2"),
    ])
}
