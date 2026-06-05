use triadic_rust::data_types::t_string::TString;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::t_enum::Degree;

use crate::binning::add_bins;
use crate::read::read_data;
use crate::sort::sort;
use crate::write::write_data;


#[test]
fn test(){
let data = read_data("data.csv".to_string()).expect("Failed to read");
let sorted_data = sort(data, TString::new("num".to_string(),Triadic::new(Degree::T)));
let (binned_data,col_name,range) = add_bins(sorted_data, TString::new("num".to_string(),Triadic::new(Degree::T)), 2);
println!("Range: {:?}", range);
println!("Column name: {:?}", col_name.get_value());
write_data(&binned_data, "binned_data.csv".to_string());
}
