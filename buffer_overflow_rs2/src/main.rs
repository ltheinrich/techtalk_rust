use std::env::args;
use std::ffi::CString;
use std::str::FromStr;

fn check_password(password: *const u8) -> i32 {
    let mut password_buffer = [b'\0'; 16];
    let mut auth_flag = 0;

    strcpy(password_buffer.as_mut_ptr(), password);
    if strcmp(password_buffer.as_ptr(), strtoc("geheim").1) {
        auth_flag = 1;
    }

    return auth_flag;
}

fn main() {
    let input = strtoc(&args().nth(1).unwrap());
    if check_password(input.1) != 0 {
        println!("Ok");
    } else {
        println!("Zugriff verweigert");
    }
}

fn strcpy(destination: *mut u8, source: *const u8) {
    let mut i = 0;
    unsafe {
        while *source.offset(i) != b'\0' {
            *destination.offset(i) = *source.offset(i);
            i += 1;
        }
    }
}

fn strcmp(left: *const u8, right: *const u8) -> bool {
    let mut i = 0;
    unsafe {
        while *left.offset(i) == *right.offset(i)
            && *left.offset(i) != b'\0'
            && *right.offset(i) != b'\0'
        {
            i += 1;
        }
        return *left.offset(i) == *right.offset(i);
    }
}

fn strtoc(s: &str) -> (CString, *const u8) {
    let cstr = CString::from_str(s).unwrap();
    let ptr = cstr.as_ptr() as *const u8;
    (cstr, ptr)
}
