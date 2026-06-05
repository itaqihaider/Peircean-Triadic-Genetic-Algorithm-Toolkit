use triadic_rust::{data_structures::{t_row::RDataType, t_table::Ttable}, data_types::{t_string::TString, triadic_type::Ttypes}};

pub fn sort(mut table: Ttable, attr: TString) -> Ttable {
for i in 0..table.get_size() {
    for j in 0..table.get_size() {
        let val1 = table.get_value(i as i32, attr.clone());
        let val2 = table.get_value(j as i32, attr.clone());
        match (val1, val2) {
            (RDataType::Integer(v1), RDataType::Integer(v2)) => {
                if v1.get_value() < v2.get_value() {
                    table.swap_rows(i as i32, j as i32);
                }
            }
            (RDataType::Float(v1), RDataType::Float(v2)) => {
                if v1.get_value() < v2.get_value() {
                    table.swap_rows(i as i32, j as i32);
                }
            }
            _ => continue,
        }
    }
}
  table
}
