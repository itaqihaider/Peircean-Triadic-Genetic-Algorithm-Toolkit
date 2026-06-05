use crate::t_enum::Degree;


#[derive(Clone, Copy)]
#[derive(PartialEq, Eq, Hash)]
pub struct Triadic {
   val: Degree
}

impl Triadic {
    pub fn new(d: Degree) -> Self{
        Triadic{val: d}
      }

      pub fn set_value(&mut self, d: Degree){
        self.val = d;
      }

     pub fn get_value(&self) -> Degree {
        self.val
    }

      pub fn copy(&self) -> Self{
        Triadic{val: self.val}
     }
}

impl Default for Triadic{
    fn default() -> Self{
        Self{val: Degree::L}
    }
}
