use dialoguer::Input;

fn main() {
    // Her bruger vi dialoguer til at bede brugeren om at skrive noget i terminalen.
    // Vi vælger typen String, fordi vi forventer tekst som svar.
    let filepath: String = Input::new()
        .with_prompt("Skriv stien til den logfil, du vil arbejde med")
        .interact_text()
        .unwrap();

    // Vi viser det, brugeren skrev.
    println!("Du skrev: {}", filepath);
}

