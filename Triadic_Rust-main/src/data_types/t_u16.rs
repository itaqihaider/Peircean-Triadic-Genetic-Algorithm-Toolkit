use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TU16 {
    value: u16,
    deg: Triadic,
}

impl TU16 {
    pub fn new(val: u16, d: Triadic) -> Self {
        TU16 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: u16) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TU16 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TU16 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TU16 {
    type ValType = u16;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
