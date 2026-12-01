use crate::{Icon, Layer::*};

pub fn file_minus_corner() -> Icon {
    Icon::new(&[
        Shadow("M13.75 23.1A3 0.6 0 1 1 19.75 23.1A3 0.6 0 1 1 13.75 23.1Z"),
        Body("M14.25 7.125L14 7L14 3.5L15 2.5L17.625 5L19.5 6.875L18.5 8L15 8Z"),
        Line("M20 14V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12"),
        Line("M14 2v5a1 1 0 0 0 1 1h5"),
        Line("M14 18h6"),
    ])
}
