use serde_json::{Result, Value::{self, Null}};
use std::{fs, string};

pub fn journal_read_one_mol(path :&str, mol : &str) -> (Vec<i64>, Vec<f64>) {

    let journal = fs::read_to_string(path).expect("File not found");
    
    let j: Value = serde_json::from_str(&journal).expect("didn't work");

    let mut injection_time: Vec<i64> = vec![]; 
    let mut injection_dose: Vec<f64> = vec![]; 

    for i in 0..j["experiences"].as_array().unwrap().len() {
        if j["experiences"][i]["ingestions"].as_array() != None {
            for k in 0.. j["experiences"][i]["ingestions"].as_array().unwrap().len() {
                if j["experiences"][i]["ingestions"][k]["substanceName"] == mol {
                    injection_dose.push(j["experiences"][i]["ingestions"][k]["dose"].as_f64().unwrap());
                    injection_time.push(j["experiences"][i]["ingestions"][k]["time"].as_i64().unwrap());
                }
            }
        }
        
    }
    let res: (Vec<i64>, Vec<f64>) = (injection_time,injection_dose);
    return res;
}

pub fn journal_get_mol_list(path :&str) -> Vec<String> {

    let journal = fs::read_to_string(path).expect("File not found");
    
    let j: Value = serde_json::from_str(&journal).expect("didn't work");

    let mut res:Vec<String>  = vec![]; 

    for i in 0..j["substanceCompanions"].as_array().unwrap().len() {
        res.push(j["substanceCompanions"][i]["substanceName"].as_str().unwrap().to_owned()); 
    }

    return res;
}

pub fn journal_get_start_end(path :&str) -> Vec<i64> {

    let journal = fs::read_to_string(path).expect("File not found");
    
    let j: Value = serde_json::from_str(&journal).expect("didn't work");

    let res: Vec<i64> = vec![
        j["experiences"][0]["ingestions"][0]["time"].as_i64().unwrap(),
        j["experiences"][j["experiences"].as_array().unwrap().len()-1]["ingestions"][0]["time"].as_i64().unwrap()
    ]; 

  
    return res;
}

