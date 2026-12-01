use std::fmt::Display;

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Find {
    pub data: Vec<Data>,
}

#[allow(dead_code)]
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    pub nomor: u8,
    pub nama_latin: String,
}

impl Display for &Data {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.nama_latin)
    }
}

