use super::triadic::Triadic;


pub trait Ttypes {
    type ValType;
     fn get_value(&self) -> Self::ValType;
     fn get_degree(&self) -> Triadic;
}
