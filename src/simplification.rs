use crate::grammar::{Glc, Production, Symbol, Variable};
use std::collections::HashSet;

// ============== Simplification ==============

pub fn simplify(glc: &mut Glc) {
    eliminate_lambda_productions(glc);
    // eliminate_unit_derivations(glc);
}

// ============== Lambda elimination ==============

// Remove produções lambda e gera as variantes de cada regra.
fn eliminate_lambda_productions(glc: &mut Glc) {
    let lambda_variables = lambda_variables(glc);

    for lambda_variable in lambda_variables {
        for productions in glc.rules.values_mut() {
            *productions = productions
                .iter()
                .filter(|&prod| *prod != Production::Lambda)
                .flat_map(|p| generate_variants(p, lambda_variable))
                .collect();

            productions.sort();
            productions.dedup();
        }
    }
}

fn lambda_variables(glc: &Glc) -> HashSet<Variable> {
    let mut lambda_variables = HashSet::new();

    for (variable, productions) in glc.rules.iter() {
        if productions.contains(&Production::Lambda) {
            lambda_variables.insert(*variable);
        }
    }

    lambda_variables
}

fn generate_variants(production: &Production, variable: Variable) -> Vec<Production> {
    let Production::Production(symbols) = production else {
        return Vec::new();
    };

    let mut removal_positions = Vec::new();

    for (index, symbol) in symbols.iter().enumerate() {
        if *symbol == Symbol::Var(variable) {
            removal_positions.push(index);
        }
    }

    let mut current = Vec::new();
    let combinations = build_combinations(symbols, &mut current, &removal_positions, 0);

    let mut variants = Vec::new();

    for variant in combinations.into_iter().filter(|p| !p.is_empty()) {
        variants.push(Production::Production(variant));
    }

    variants
}

fn build_combinations(
    symbols: &[Symbol],
    current: &mut Vec<Symbol>,
    removal_positions: &[usize],
    index: usize,
) -> HashSet<Vec<Symbol>> {
    let mut combinations = HashSet::new();

    if symbols.len() == index {
        combinations.insert(current.clone());
        return combinations;
    }

    if removal_positions.contains(&index) {
        combinations.extend(build_combinations(
            symbols,
            current,
            removal_positions,
            index + 1,
        ));
    }

    current.push(symbols[index]);
    combinations.extend(build_combinations(
        symbols,
        current,
        removal_positions,
        index + 1,
    ));
    current.pop();

    combinations
}

// ============== Remove unit derivations ==============

// fn eliminate_unit_derivations(glc: &mut Glc) {
//     let derivations = unit_productions(glc);
// }
//
// fn unit_productions(glc: &Glc) -> HashMap<Variable, Variable> {
//     let mut acc_unit_derivations = HashMap::new();
//
//     for (key, production) in glc.rules.iter() {
//         for p in production {
//
//             if production.len() == 1 &&  let Symbol::Var(v) = production[0]  {
//
//                 acc_unit_derivations.insert(key, p[0])
//             }
//             if production.len() == 1 && matches!(production[0], Symbol::Variable(_)) {
//             }
//         }
//     }
//     todo!()
// }
