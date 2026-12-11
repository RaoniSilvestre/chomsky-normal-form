use chomsky::{fnc, logger, parser::parse_glc, simplification::simplify};
use std::{env::args, fs::File, io::Write};

const ERR_MSG: &str = "Uso: chomsky [--verbose] <arquivo_entrada> <arquivo_saida>";

fn main() -> Result<(), anyhow::Error> {
    let mut verbose = false;
    let mut positional = Vec::new();

    for arg in args().skip(1) {
        if arg == "--verbose" {
            verbose = true;
        } else {
            positional.push(arg);
        }
    }

    if positional.len() != 2 {
        eprintln!("{ERR_MSG}");
        std::process::exit(2);
    }

    let entrada = positional.remove(0);
    let saida = positional.remove(0);

    logger::init(verbose)?;

    let glc = parse_glc(entrada)?;
    let glc = simplify(glc);

    if glc.rules.is_empty() && !glc.generates_lambda {
        eprintln!("A linguagem gerada é vazia.");
    }

    let glc = fnc::chomsky(glc);

    let mut file = File::create(&saida)?;
    file.write_all(glc.to_string().as_bytes())?;

    let glc2 = parse_glc(saida)?;
    println!("{glc2}");

    Ok(())
}
