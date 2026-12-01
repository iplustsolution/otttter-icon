use crate::{Icon, Layer::*};

pub fn shuffle() -> Icon {
    Icon::new(&[
        Line("m18 14 4 4-4 4"),
        Line("m18 2 4 4-4 4"),
        Line("M2 18h1.973a4 4 0 0 0 3.3-1.7l5.454-8.6a4 4 0 0 1 3.3-1.7H22"),
        Line("M2 6h1.972a4 4 0 0 1 3.6 2.2"),
        Line("M22 18h-6.041a4 4 0 0 1-3.3-1.8l-.359-.45"),
    ])
}
