
pub fn program_name() -> &'static str {
    match option_env!("NAME") {
        Some(v) => v,
        None => "Bytes Destroyer",
    }
}

pub fn contact_email() -> &'static str {
    match option_env!("EMAIL") {
        Some(v) => v,
        None => "example@example.com",
    }
}