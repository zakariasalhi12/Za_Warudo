pub fn program_name() -> &'static str {
    match option_env!("NAME") {
        Some(v) => v,
        None => "Savior",
    }
}
