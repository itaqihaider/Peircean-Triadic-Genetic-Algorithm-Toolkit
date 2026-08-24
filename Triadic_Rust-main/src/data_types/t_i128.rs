use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TI128 {
    value: i128,
    deg: Triadic,
}

impl TI128 {
    pub fn new(val: i128, d: Triadic) -> Self {
        TI128 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: i128) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TI128 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TI128 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TI128 {
    type ValType = i128;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
