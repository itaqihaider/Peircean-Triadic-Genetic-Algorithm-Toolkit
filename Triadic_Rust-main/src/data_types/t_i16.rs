use super::triadic::Triadic;
use crate::data_types::triadic_type::Ttypes;

#[derive(Clone, Copy)]
pub struct TI16 {
    value: i16,
    deg: Triadic,
}

impl TI16 {
    pub fn new(val: i16, d: Triadic) -> Self {
        TI16 { value: val, deg: d }
    }

    pub fn set_value(&mut self, val: i16) {
        self.value = val;
    }
    pub fn set_degree(&mut self, d: Triadic) {
        self.deg = d;
    }

    pub fn copy(&self) -> Self {
        TI16 {
            value: self.value,
            deg: self.deg,
        }
    }
}

impl Default for TI16 {
    fn default() -> Self {
        Self {
            value: 0,
            deg: Triadic::default(),
        }
    }
}

impl Ttypes for TI16 {
    type ValType = i16;
    fn get_value(&self) -> Self::ValType {
        self.value
    }
    fn get_degree(&self) -> Triadic {
        self.deg
    }
}
