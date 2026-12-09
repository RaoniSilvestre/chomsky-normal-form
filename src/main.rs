use chomsky::{parser::parse_glc, simplification::simplify};
use std::env::args;

const ERR_MSG: &str = "Padrão de uso é <arquivo_entrada> <arquivo_saida>";

fn main() -> Result<(), anyhow::Error> {
    let entrada = args().nth(1).expect(ERR_MSG);
    let _saida = args().nth(2).expect(ERR_MSG);

    let mut glc = parse_glc(entrada)?;

    println!("{}", glc);

    println!("==================");

    simplify(&mut glc);

    println!("{}", glc);

    Ok(())
}
