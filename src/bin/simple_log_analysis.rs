use dialoguer::Input;
use std::fs;

// Denne struct samler statistik om logfilen.
struct LogStats {
    total_lines: usize,
    info_count: usize,
    warning_count: usize,
    error_count: usize,
}

fn main() {
    println!("Mini log-analyseværktøj");
    println!("-----------------------");

    // Brugeren bliver bedt om at skrive stien til en logfil.
    let filepath: String = Input::new()
        .with_prompt("Skriv stien til logfilen")
        .interact_text()
        .unwrap();

    // Vi forsøger at læse filen som tekst.
    // Hvis noget går galt, håndterer vi fejlen pænt med match.
    match fs::read_to_string(&filepath) {
        Ok(content) => {
            let stats = analyze_log(&content);
            print_stats(&stats);
        }
        Err(error) => {
            println!("Kunne ikke læse filen: {}", error);
        }
    }
}

// Denne funktion analyserer hele logfilens tekst.
fn analyze_log(content: &str) -> LogStats {
    let mut stats = LogStats {
        total_lines: 0,
        info_count: 0,
        warning_count: 0,
        error_count: 0,
    };

    // Vi går linje for linje gennem filens indhold.
    for line in content.lines() {
        stats.total_lines += 1;

        // Her bruger vi contains, fordi det er en enkel måde at finde logniveauet på.
        // Det er ikke den mest avancerede parsing, men det er fint til et grundeksempel.
        if line.contains(" INFO ") {
            stats.info_count += 1;
        } else if line.contains(" WARNING ") {
            stats.warning_count += 1;
        } else if line.contains(" ERROR ") {
            stats.error_count += 1;
        }
    }

    stats
}

// Denne funktion udskriver statistik på en overskuelig måde.
fn print_stats(stats: &LogStats) {
    println!();
    println!("Resultat af analysen");
    println!("--------------------");
    println!("Antal linjer: {}", stats.total_lines);
    println!("INFO: {}", stats.info_count);
    println!("WARNING: {}", stats.warning_count);
    println!("ERROR: {}", stats.error_count);
}