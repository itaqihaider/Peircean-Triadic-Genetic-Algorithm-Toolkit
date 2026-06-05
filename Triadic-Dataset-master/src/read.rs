use std::{fs::File, io::BufReader};
use csv::Reader;
use triadic_rust::{data_structures::{t_row::{RDataType, TRow}, t_table::Ttable}, data_types::{t_bool::TBool, t_char::TChar, t_f32::TF32, t_i32::TI32, t_string::TString, triadic::Triadic}, t_enum::ConvertToDegree};
use std::str::FromStr;

pub fn read_data(file_path: String) -> Result<Ttable, std::io::Error>{

    let f: File;
    match File::open(file_path) {
        Ok(file) => {
            println!("File successfully opened!");
            f = file;
        }
        Err(err) => {
            return Err(err);
        }
    }
    let reader = BufReader::new(f);

    let mut table = Ttable::new();


    let mut csv_reader = Reader::from_reader(reader);

    let headers = csv_reader.headers()?;
    let mut i = 0;
        for header in headers{
            if i % 2 == 1{
                i += 1;
                continue;
            }
            i += 1;

            let names= header.split('/');

            let mut name = String::new();
            let mut temp_deg = char::default();
            for (j,w) in names.enumerate(){
                if j == 0{
                    name = w.to_string();
                }
                else{
                    let d = w.split(' ');

                    for (_k,w2) in d.enumerate(){
                        let temp: Result<char, _> = w2.to_string().trim().parse();
                        if let Ok(val) = temp {
                            temp_deg = val;
                        }
                        else {
                            temp_deg = 'L';
                        }
                        break;
                    }
                }
            };
            let n = TString::new(name.clone(), Triadic::new(temp_deg.enum_convert()));
            table.insert_header(&n);
        }


let records = csv_reader.records();
 for record in records.into_iter(){
    match record {
        Ok(record) => {
            let mut i = 0;
            let mut temp = RDataType::Empty;
            let mut row = TRow::new();
            for r in &record{
                if i % 2 == 0{
                    temp = convert_input(r.to_string());
                }
                    else {
                        let mut deg = 'L';
                        let t_deg: Result<char, _> = r.to_string().trim().parse();
                        match t_deg {
                            Ok(val) => {

                            deg = val;
                            },
                            Err(_err) => {
                                match temp {
                                    RDataType::Empty => {

                                        let index: i32 = (i-1)/2;
                                        let attr = table.get_header(index);
                                        row.insert(&attr, &temp);
                                        continue;
                                    },
                                    _ => {

                                    }
                                }
                            },
                        }
                        let d = Triadic::new(deg.enum_convert());
                        let index: i32 = (i-1)/2;
                        let attr = table.get_header(index);
                        match temp {
                            RDataType::Char(ref mut v) => v.set_degree(d),
                            RDataType::Float(ref mut v) => v.set_degree(d),
                            RDataType::Integer(ref mut v) => v.set_degree(d),
                            RDataType::String(ref mut v) => v.set_degree(d),
                            RDataType::Bool(ref mut v) => v.set_degree(d),
                            RDataType::Empty => {
                                temp = RDataType::String(TString::new("".to_string(), Triadic::new('f'.enum_convert())));
                            }
                        }
                        row.insert(&attr, &temp);
                }
                i += 1;
            }
            table.insert_row(&row);
        }
        Err(error) => {
            println!("Error while reading record: {}", error);
        }
    }
 }
    Ok(table)
}

pub fn convert_input(input: String)-> RDataType {
    let temp = input.trim();
    if temp.is_empty(){
        return RDataType::Empty;
    }
    match i32::from_str(&input){
        Ok(num) => {
           return RDataType::Integer(TI32::new(num, Triadic::default()))
        },
        Err(_err) => {
            match f32::from_str(&input){
                Ok(num) => {
                    return RDataType::Float(TF32::new(num, Triadic::default()))
                },
                Err(_err) => {
                    match char::from_str(&input){
                        Ok(c) => {
                            return RDataType::Char(TChar::new(c, Triadic::default()))
                        },
                        Err(_err) => {
                            let temp = input.to_ascii_lowercase();
                            match bool::from_str(&temp) {
                                Ok(b) => {
                                    return RDataType::Bool(TBool::new(b, Triadic::default()))
                                },
                                Err(_err) => {
                                    return RDataType::String(TString::new(input, Triadic::default()))
                                },
                            }
                        }
                    }
                }
            }
        },
    }
}
