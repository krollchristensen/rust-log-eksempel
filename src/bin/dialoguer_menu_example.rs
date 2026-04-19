use dialoguer::Select;

fn main() {
    // Vi laver en liste med valgmuligheder, som brugeren kan vælge imellem.
    let menu_items = vec![
        "Analyser logfil",
        "Generer stor logfil",
        "Afslut",
    ];

    // Select viser en lille menu i terminalen.
    // Brugeren kan bevæge sig op og ned og trykke Enter.
    let selection = Select::new()
        .with_prompt("Vælg en handling")
        .items(&menu_items)
        .default(0)
        .interact()
        .unwrap();

    // selection er et tal, som svarer til indeks i listen.
    println!("Du valgte: {}", menu_items[selection]);
}