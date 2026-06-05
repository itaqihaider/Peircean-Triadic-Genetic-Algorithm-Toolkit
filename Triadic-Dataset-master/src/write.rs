use std::fs::File;

use csv::Writer;
use triadic_rust::{data_structures::{t_row::RDataType, t_table::Ttable}, data_types::{t_string::TString, triadic::Triadic, triadic_type::Ttypes}, t_enum::{get_char_from_enum, Degree}};

pub fn write_data(data: &Ttable, filename: String) {
    let file = File::create(filename);
    match file {
        Ok(f) => {
            let mut writer = Writer::from_writer(f);

            let header_list = data.get_headers_list().get_value();
            let mut headers = Vec::<String>::new();
            for i in header_list.iter(){
                let d = &get_char_from_enum(i.get_degree().get_value()).to_string();
                let val = i.get_value() + "/" + d + " val";
                let deg = i.get_value() + "/" + d + " deg";
                headers.push(val);
                headers.push(deg);
            }
            let _ = writer.write_record(headers);

            for i in 0..data.get_size(){
                let mut row =Vec::<String>::new();
                let trow=data.get_row(i as i32);

                for name in header_list.iter(){
                    let val = trow.get_value(name);
                    match val {
                        Some(v) =>{
                            let temp= convert_rdatatype_to_string(v);
                            row.push(temp.get_value());
                            let d = get_char_from_enum(temp.get_degree().get_value()).to_string();
                            row.push(d);
                        },
                        None =>continue
                    }
                }

                let _ = writer.write_record(row);

            }
        }
        Err(err) => {
            println!("{}",err);
        }
    }


}

pub fn convert_rdatatype_to_string(val:RDataType)-> TString{
    match val {
        RDataType::Float(tf32) => {
            TString::new(tf32.get_value().to_string(), tf32.get_degree())
        },
        RDataType::String(tstring) => {
            tstring
        },
        RDataType::Integer(ti32) => {
            TString::new(ti32.get_value().to_string(), ti32.get_degree())
        },
        RDataType::Char(tchar) => {
            TString::new(tchar.get_value().to_string(), tchar.get_degree())
        },
        RDataType::Bool(tbool) => {
            TString::new(tbool.get_value().to_string(), tbool.get_degree())

        },
        RDataType::Empty => {
            TString::new("".to_owned(), Triadic::new(Degree::F))

        },
    }
}
