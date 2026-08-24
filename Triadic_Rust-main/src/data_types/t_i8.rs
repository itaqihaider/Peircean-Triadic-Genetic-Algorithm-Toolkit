use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TI8 {
    value: i8,
    deg: Triadic,
}

impl TI8 {
    pub fn new(val: i8, d: Triadic) -> Self {
        TI8 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: i8) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TI8 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TI8 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TI8 {
    type ValType = i8;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
