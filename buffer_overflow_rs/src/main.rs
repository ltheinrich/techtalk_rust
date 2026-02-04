use std::env::args;
use std::ffi::CString;
use std::str::FromStr;

fn check_password(password: &[u8]) -> i32 {
    let mut password_buffer = [b'\0'; 16];
    let mut auth_flag = 0;

    strcpy(&mut password_buffer, password);
    if strcmp(&password_buffer, &strtoc("geheim")) {
        auth_flag = 1;
    }

    return auth_flag;
}

fn main() {
    let input = strtoc(&args().nth(1).unwrap());
    if check_password(&input) != 0 {
        println!("Ok");
    } else {
        println!("Zugriff verweigert");
    }
}

fn strcpy(destination: &mut [u8], source: &[u8]) {
    let mut i = 0;
    while source[i] != b'\0' {
        destination[i] = source[i];
        i += 1;
    }
}

fn strcmp(left: &[u8], right: &[u8]) -> bool {
    let mut i = 0;
    while left[i] == right[i] && left[i] != b'\0' && right[i] != b'\0' {
        i += 1;
    }
    return left[i] == right[i];
}

fn strtoc(s: &str) -> Vec<u8> {
    CString::from_str(s).unwrap().as_bytes_with_nul().to_vec()
}
