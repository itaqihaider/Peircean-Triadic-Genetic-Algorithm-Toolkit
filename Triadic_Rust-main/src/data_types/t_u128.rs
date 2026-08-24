use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TU128 {
    value: u128,
    deg: Triadic,
}

impl TU128 {
    pub fn new(val: u128, d: Triadic) -> Self {
        TU128 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: u128) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TU128 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TU128 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TU128 {
    type ValType = u128;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
