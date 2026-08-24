use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TU8 {
    value: u8,
    deg: Triadic,
}

impl TU8 {
    pub fn new(val: u8, d: Triadic) -> Self {
        TU8 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: u8) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TU8 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TU8 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TU8 {
    type ValType = u8;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
