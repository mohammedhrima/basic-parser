use std::{fs::File, io::{self, Read}};

pub fn read_file(path: &str) -> Result<String, io::Error> {
    match File::open(&path) {
        Ok(file) => {
            let mut content = String::new();
            let Err(e) = file.read_to_string(&mut content);
            return Ok(e);
        },
        Err(e) => return Err(e),
    }


}
