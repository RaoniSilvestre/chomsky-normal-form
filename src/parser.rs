use crate::grammar::{Glc, Letter, ProductionWithLambda, Symbol, Variable};
use anyhow::{Context, bail};
use std::{collections::HashMap, fs, str::Lines};

pub fn parse_glc(path: String) -> Result<Glc<ProductionWithLambda>, anyhow::Error> {
    let glc = fs::read_to_string(path)?;
    let mut lines = glc.lines();

    let variables = parse_variables(lines.next().unwrap())?;
    let alphabeth = parse_alphabet(lines.next().unwrap())?;
    let initial = parse_initial(&variables, lines.next().unwrap())?;
    let rules = parse_rules(lines, &variables, &alphabeth)?;

    let generates_lambda = rules[&initial].contains(&ProductionWithLambda::Lambda);

    Ok(Glc {
        rules,
        initial,
        variables,
        alphabeth,
        generates_lambda,
    })
}

// ============== Variable parsing ==============
//
// Var = {S, A, B}

#[derive(Debug, Clone, Copy)]
enum VariableState {
    Inicial,
    Vars,
    Eq,
    OpenBracket,
    Variable,
    Comma,
    CloseBracket,
}

pub fn parse_variables(value: &str) -> Result<Vec<Variable>, anyhow::Error> {
    let mut state = VariableState::Inicial;

    let tokens = value
        .split_whitespace()
        .flat_map(|s| s.split_inclusive(&['=', '{', '}', ',']))
        .flat_map(|s| {
            // Se o delimitador ficou colado no fim (ex: "X_12,"), separa em ["X_12", ","]
            if let Some(prefix) = s.strip_suffix(['=', '{', '}', ',']) {
                let delim = &s[prefix.len()..];
                [prefix, delim].into_iter()
            } else {
                [s, ""].into_iter()
            }
        })
        .filter(|s| !s.is_empty());

    let mut variables = Vec::new();

    for token in tokens {
        state = match (state, token) {
            (VariableState::Inicial, "Var") => VariableState::Vars,
            (VariableState::Vars, "=") => VariableState::Eq,
            (VariableState::Eq, "{") => VariableState::OpenBracket,
            (VariableState::OpenBracket, s) => {
                let variable = s.try_into()?;

                variables.push(variable);

                VariableState::Variable
            }
            (VariableState::Variable, ",") => VariableState::Comma,
            (VariableState::Comma, s) => {
                let variable = s.try_into()?;

                variables.push(variable);

                VariableState::Variable
            }
            (VariableState::Variable, "}") => VariableState::CloseBracket,
            _ => bail!("Invalid token ordering: {state:?}, {token}"),
        }
    }

    Ok(variables)
}

// ============== Alphabeth parsing ==============
//
// Alf = {a, b, c}

#[derive(Debug)]
enum AlphabetState {
    Inicial,
    Alf,
    Eq,
    OpenBracket,
    Terminal,
    Comma,
    CloseBracket,
}

pub fn parse_alphabet(value: &str) -> Result<Vec<Letter>, anyhow::Error> {
    let mut state = AlphabetState::Inicial;

    let tokens = value
        .split_whitespace()
        .flat_map(|s| {
            if s == "Alf" {
                s.split("\0")
            } else {
                s.split("")
            }
        })
        .filter(|s| !s.is_empty());

    let mut variables = Vec::new();

    for token in tokens {
        state = match (state, token) {
            (AlphabetState::Inicial, "Alf") => AlphabetState::Alf,
            (AlphabetState::Alf, "=") => AlphabetState::Eq,
            (AlphabetState::Eq, "{") => AlphabetState::OpenBracket,
            (AlphabetState::OpenBracket, s) => {
                push_letter(&mut variables, s)?;

                AlphabetState::Terminal
            }
            (AlphabetState::Terminal, ",") => AlphabetState::Comma,
            (AlphabetState::Comma, s) => {
                push_letter(&mut variables, s)?;

                AlphabetState::Terminal
            }
            (AlphabetState::Terminal, "}") => AlphabetState::CloseBracket,
            _ => bail!("Invalid token ordering"),
        }
    }

    Ok(variables)
}

fn push_letter(alphabet: &mut Vec<Letter>, s: &str) -> Result<(), anyhow::Error> {
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => alphabet.push(Letter::try_from(c)?),
        _ => bail!("Variable should have only one character"),
    }

    Ok(())
}

// ============== Initial parsing ==============
//
// Inicial: S

pub fn parse_initial(variables: &[Variable], s: &str) -> Result<Variable, anyhow::Error> {
    let raw = s
        .trim()
        .strip_prefix("inicial:")
        .context("Should start with \"inicial:\"")?
        .trim();

    let mut chars = raw.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        bail!("'{raw}' is not a valid single-character Variable.");
    };

    let variable = Variable::try_from(c)?;

    if !variables.contains(&variable) {
        bail!("Initial variable '{c}' is not declared in Variables.")
    }

    Ok(variable)
}

// ============== Rules parsing ==============
//
// Regras: {
// S -> AB
// A -> aA | a
// B -> bB | lambda
// }

pub fn parse_rules(
    mut lines: Lines<'_>,
    variables: &[Variable],
    alphabeth: &[Letter],
) -> Result<HashMap<Variable, Vec<ProductionWithLambda>>, anyhow::Error> {
    let mut rules: HashMap<Variable, Vec<ProductionWithLambda>> = HashMap::new();

    let header = lines.next().unwrap();
    assert_eq!(header, "Regras: {");

    for line in lines {
        if line == "}" {
            break;
        }

        let line = line.trim();

        let Some((variable, productions)) = line.split_once("->") else {
            bail!("Should have a \"->\"")
        };

        let productions = parse_productions(productions, variables, alphabeth)?;
        let variable = Variable::try_from(variable)?;

        rules.insert(variable, productions);
    }

    Ok(rules)
}

// Parse something like "aBc | Baa | acB"
pub fn parse_productions(
    s: &str,
    variables: &[Variable],
    alphabeth: &[Letter],
) -> Result<Vec<ProductionWithLambda>, anyhow::Error> {
    let s = s.trim();
    let parts = s.split("|");

    let mut productions = Vec::new();

    for part in parts {
        let part = part.trim();
        let production = parse_production(part, variables, alphabeth)?;
        productions.push(production);
    }

    Ok(productions)
}

// Parse something like "aBc"
fn parse_production(
    s: &str,
    variables: &[Variable],
    alphabeth: &[Letter],
) -> Result<ProductionWithLambda, anyhow::Error> {
    if s == "lambda" {
        return Ok(ProductionWithLambda::Lambda);
    }

    let mut productions = Vec::new();
    let mut chars = s.char_indices().peekable();

    while let Some((start, c)) = chars.next() {
        if c.is_uppercase() {
            let mut end = start + c.len_utf8();

            if let Some(&(_, '_')) = chars.peek() {
                chars.next();
                end += '_'.len_utf8();

                while let Some(&(idx, d)) = chars.peek() {
                    if d.is_ascii_digit() {
                        end = idx + d.len_utf8();
                        chars.next();
                    } else {
                        break;
                    }
                }
            }

            let var = Variable::try_from(&s[start..end])?;

            if !variables.contains(&var) {
                bail!("Variable '{var}' does not exist in variables list.");
            }

            productions.push(Symbol::Var(var));
        } else {
            let letter = Letter::try_from(c)?;
            if !alphabeth.contains(&letter) {
                bail!("Terminal '{c}' does not exist in alphabeth.");
            }
            productions.push(Symbol::Letter(letter));
        }
    }

    Ok(ProductionWithLambda::Production(productions))
}
