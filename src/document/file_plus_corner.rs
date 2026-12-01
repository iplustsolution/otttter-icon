use crate::{Icon, Layer::*};

pub fn file_plus_corner() -> Icon {
    Icon::new(&[
        Shadow("M13.75 23.1A3 0.6 0 1 1 19.75 23.1A3 0.6 0 1 1 13.75 23.1Z"),
        Body("M14.25 7.125L14 7L14 3.5L15 2.5L17.625 5L19.5 6.875L18.5 8L15 8Z"),
        Line("M11.35 22H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.706.706l3.588 3.588A2.4 2.4 0 0 1 20 8v5.35"),
        Line("M14 2v5a1 1 0 0 0 1 1h5"),
        Line("M14 19h6"),
        Line("M17 16v6"),
    ])
}
