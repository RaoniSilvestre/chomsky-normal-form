use chomsky::{fnc, parser::parse_glc, simplification::simplify};
use std::env::args;

const ERR_MSG: &str = "Padrão de uso é <arquivo_entrada> <arquivo_saida>";

fn main() -> Result<(), anyhow::Error> {
    let entrada = args().nth(1).expect(ERR_MSG);
    let _saida = args().nth(2).expect(ERR_MSG);

    let glc = parse_glc(entrada)?;
    let glc = simplify(glc);
    let glc = fnc::chomsky(glc);

    println!("{glc}");
    println!("==================");

    Ok(())
}
