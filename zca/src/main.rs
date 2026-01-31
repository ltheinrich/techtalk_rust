fn main() {
    let items = vec![
        "FHDW",
        "TechTalk",
        "FHDW Hannover",
        "Rust",
        "Ferris",
        "Studium",
    ];

    let len_sum_gt_5: usize = items
        .iter()
        .filter(|item| item.len() > 5)
        .map(|item| item.len())
        .sum();
    println!("Summierte Länge der Elemente mit >5 Zeichen: {len_sum_gt_5}");
}
