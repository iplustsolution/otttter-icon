use crate::{Icon, Layer::*};

pub fn power() -> Icon {
    Icon::new(&[Line("M12 2v10"), Line("M18.4 6.6a9 9 0 1 1-12.77.04")])
}
