fn main() {
    let user_id = get_user_id("TechTalk1");

    println!(
        "User-ID: {}",
        user_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "nicht vorhanden".to_string())
    );

    match user_id {
        Some(id) => println!("Vorhandene User-ID: {id}"),
        None => println!("Nicht vorhandene User-ID"),
    };
}

fn get_user_id(name: &str) -> Option<u32> {
    match name {
        "TechTalk" => Some(1),
        "FHDW" => Some(2),
        _ => None,
    }
}
